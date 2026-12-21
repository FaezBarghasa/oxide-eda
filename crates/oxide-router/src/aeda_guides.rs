use oxide_aeda::RouteEntry;

/// Parsed `@T` global routing guide for hierarchical detailed routing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GlobalRoutingGuide {
    /// Bus corridor macro, e.g. `~bus(F,east)`.
    BusCorridor {
        net_pattern: String,
        layer: String,
        direction: String,
        width: String,
    },
    /// Pin-anchored path, e.g. `F:J1.DP h50 D_ESD.IO1`.
    PinAnchored {
        net: String,
        width: String,
        hops: Vec<String>,
    },
}

/// Parse an AEDA `@T` entry into a [`GlobalRoutingGuide`].
pub fn parse_routing_guide(entry: &RouteEntry) -> GlobalRoutingGuide {
    let trimmed = entry.path.trim();
    if let Some(inner) = trimmed
        .strip_prefix("~bus(")
        .and_then(|s| s.strip_suffix(')'))
    {
        let mut parts = inner.split(',').map(str::trim);
        let layer = parts.next().unwrap_or("F").to_string();
        let direction = parts.next().unwrap_or("east").to_string();
        return GlobalRoutingGuide::BusCorridor {
            net_pattern: entry.net.clone(),
            layer,
            direction,
            width: entry.width.clone(),
        };
    }

    let hops = trimmed
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .collect();

    GlobalRoutingGuide::PinAnchored {
        net: entry.net.clone(),
        width: entry.width.clone(),
        hops,
    }
}

/// PCBSchemaGen Thompson Sampling arm-acquiring bandit for candidate repair when `r < 1.0`.
/// Prior: `Beta(1 + 5*r_a, 1 + 5*(1 - r_a))`; posterior mean = `(1 + 5*r_a + S_a) / (7 + N_a)`.
#[derive(Debug, Clone)]
pub struct BanditArm {
    pub id: usize,
    pub prior_reward: f64,
    pub pulls: u32,
    pub successes: f64,
}

impl BanditArm {
    pub fn new(id: usize, initial_reward: f64) -> Self {
        Self {
            id,
            prior_reward: initial_reward.clamp(0.0, 1.0),
            pulls: 0,
            successes: 0.0,
        }
    }

    pub fn posterior_mean(&self) -> f64 {
        (1.0 + 5.0 * self.prior_reward + self.successes) / (7.0 + self.pulls as f64)
    }

    pub fn update(&mut self, reward: f64) {
        self.pulls += 1;
        self.successes += reward.clamp(0.0, 1.0);
    }
}
