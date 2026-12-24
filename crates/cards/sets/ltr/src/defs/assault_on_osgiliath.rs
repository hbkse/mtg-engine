use crate::helpers::*;
use crate::ids::ASSAULT_ON_OSGILIATH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Assault on Osgiliath: Amass Orcs X, then Goblins and Orcs you control gain double strike and haste until end of turn. (To amass Orcs X, put X +1/+1 counters on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
pub fn card() -> CardDefinition {
    let goblins_and_orcs = || {
        Objects::Matching(
            ObjectFilter::permanent()
                .you_control()
                .with(Predicate::Subtype(strings(&["Goblin", "Orc"]))),
        )
    };
    CardDefinition::sorcery(ASSAULT_ON_OSGILIATH, "Assault on Osgiliath", "{X}{R}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::amass(PlayerRef::Controller, "Orc", Amount::X),
            Effect::gain_keyword(goblins_and_orcs(), Keyword::DoubleStrike),
            Effect::gain_keyword(goblins_and_orcs(), Keyword::Haste),
        ]),
    )
}
