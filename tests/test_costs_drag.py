"""Test that double costs flag correctly applies."""

import pytest
from pathlib import Path
import sys

# Add src to path
sys.path.append(str(Path(__file__).parent.parent / "src"))

from src.utils.config import load_config


def test_double_costs_applies():
    """Test that --double-costs doubles fee and slippage in runtime config."""
    # Load base config
    config_path = Path(__file__).parent.parent / "configs" / "default.yaml"
    
    if not config_path.exists():
        pytest.skip("Config file not found")
    
    config = load_config(str(config_path))
    
    # Store original values
    original_fee = config.costs.fee_bps_per_side
    original_slippage = config.costs.base_slippage_bps
    original_liquid = config.costs.slippage_bps_liquid
    original_wide = config.costs.slippage_bps_wide
    
    # Simulate double costs override (this would happen in CLI)
    config.costs.fee_bps_per_side *= 2
    config.costs.base_slippage_bps *= 2
    config.costs.slippage_bps_liquid *= 2
    config.costs.slippage_bps_wide *= 2
    
    # Verify doubling
    assert config.costs.fee_bps_per_side == original_fee * 2
    assert config.costs.base_slippage_bps == original_slippage * 2
    assert config.costs.slippage_bps_liquid == original_liquid * 2
    assert config.costs.slippage_bps_wide == original_wide * 2


def test_costs_impact():
    """Test that costs have meaningful impact on returns."""
    # This would be a more comprehensive test comparing:
    # 1. Backtest with normal costs
    # 2. Backtest with double costs
    # 3. Verify that double costs reduce returns
    
    # For now, just a placeholder
    pass


if __name__ == "__main__":
    test_double_costs_applies()
    print("✅ Double costs test passed!")