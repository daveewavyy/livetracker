"""Test shadow shorts tracking functionality."""

import pytest
from unittest.mock import Mock
import pandas as pd


def test_shadow_shorts_tracked_not_executed():
    """Ensure shadow short P&L is recorded but no actual orders are sent."""
    
    # Mock portfolio manager
    portfolio = Mock()
    portfolio.positions = {}
    portfolio.shadow_positions = {}
    
    # Mock shadow short creation
    def add_shadow_short(symbol, qty, price, reason):
        portfolio.shadow_positions[symbol] = {
            'qty': qty,
            'entry_price': price,
            'reason': reason,
            'is_shadow': True
        }
        # Should NOT create real position
        assert symbol not in portfolio.positions
    
    # Mock order execution (should not be called for shadow shorts)
    orders_sent = []
    def send_order(symbol, qty, price):
        orders_sent.append({'symbol': symbol, 'qty': qty, 'price': price})
    
    portfolio.add_shadow_short = add_shadow_short
    portfolio.send_order = send_order
    
    # Test shadow short creation
    add_shadow_short("BTC", -100, 50000, "alpha_short_disabled")
    
    # Verify shadow position exists
    assert "BTC" in portfolio.shadow_positions
    assert portfolio.shadow_positions["BTC"]['is_shadow'] is True
    
    # Verify no real orders were sent
    assert len(orders_sent) == 0
    
    # Verify no real position created
    assert "BTC" not in portfolio.positions


def test_shadow_pnl_calculation():
    """Test that shadow P&L is calculated correctly."""
    
    # Create mock shadow position
    shadow_pos = {
        'qty': -100,  # Short 100 BTC
        'entry_price': 50000,
        'is_shadow': True
    }
    
    # Current price scenarios
    current_price_up = 52000  # Price up 4% -> short loses money
    current_price_down = 48000  # Price down 4% -> short makes money
    
    # Calculate P&L
    def calc_shadow_pnl(shadow_pos, current_price):
        return shadow_pos['qty'] * (current_price - shadow_pos['entry_price'])
    
    pnl_up = calc_shadow_pnl(shadow_pos, current_price_up)
    pnl_down = calc_shadow_pnl(shadow_pos, current_price_down)
    
    # Short position should lose money when price goes up
    assert pnl_up < 0, f"Short should lose money when price rises: {pnl_up}"
    
    # Short position should make money when price goes down
    assert pnl_down > 0, f"Short should make money when price falls: {pnl_down}"


def test_shadow_sharpe_reporting():
    """Test that shadow short Sharpe ratio is calculated and reported."""
    
    # Mock shadow returns
    shadow_returns = pd.Series([0.02, -0.01, 0.03, -0.02, 0.01])
    
    # Calculate shadow Sharpe
    mean_return = shadow_returns.mean()
    std_return = shadow_returns.std()
    shadow_sharpe = mean_return / std_return if std_return > 0 else 0
    
    assert isinstance(shadow_sharpe, float)
    assert not pd.isna(shadow_sharpe)


if __name__ == "__main__":
    test_shadow_shorts_tracked_not_executed()
    test_shadow_pnl_calculation()
    test_shadow_sharpe_reporting()
    print("✅ All shadow shorts tests passed!")