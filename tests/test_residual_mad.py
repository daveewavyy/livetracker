"""Test robust residual calculations using MAD."""

import numpy as np


def robust_sigma(x):
    """Calculate robust standard deviation using MAD."""
    med = np.median(x)
    mad = np.median(np.abs(x - med))
    return 1.4826 * mad


def test_mad_not_spike_sensitive():
    """Test that MAD is not sensitive to outliers/spikes."""
    rng = np.random.default_rng(0)
    
    # Create normal data with one large outlier
    normal_data = rng.normal(0, 1, 1000)
    data_with_spike = np.append(normal_data, 20.0)
    
    # Robust sigma should not be blown up by the spike
    robust_std = robust_sigma(data_with_spike)
    
    assert robust_std < 3.0, f"Robust sigma {robust_std} should be < 3.0 despite spike"
    
    # Compare with regular std which should be much higher
    regular_std = np.std(data_with_spike)
    assert regular_std > robust_std, "Regular std should be higher than robust sigma"


def test_mad_normal_data():
    """Test MAD on normal data (should be close to true std)."""
    rng = np.random.default_rng(42)
    normal_data = rng.normal(0, 2.0, 10000)
    
    robust_std = robust_sigma(normal_data)
    true_std = np.std(normal_data)
    
    # Should be close for normal data
    assert abs(robust_std - true_std) < 0.5, f"MAD {robust_std} should be close to std {true_std}"


if __name__ == "__main__":
    test_mad_not_spike_sensitive()
    test_mad_normal_data()
    print("✅ All MAD robustness tests passed!")