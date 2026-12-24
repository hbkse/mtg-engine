use crate::helpers::*;
use crate::ids::SURROUNDED_BY_ORCS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Surrounded by Orcs: Amass Orcs 3, then target player mills X cards, where X is the amassed Army's power. (To amass Orcs 3, put three +1/+1 counters on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SURROUNDED_BY_ORCS, "Surrounded by Orcs", "{3}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::amass_you("Orc", 3).named("army"),
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Quantity {
                    of: Objects::named("army"),
                    what: Quantity::Power,
                },
            },
        ]),
    )
}
