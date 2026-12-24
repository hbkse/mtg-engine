use crate::helpers::*;
use crate::ids::WING_STORM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Wing Storm: Wing Storm deals damage to each player equal to twice the number of creatures that player controls with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WING_STORM, "Wing Storm", "{2}{G}").spell(vec![], {
        let twice_the_fliers = |of: ObjectFilter| Amount::Scaled(Box::new(count(of)), 2);
        let flier = || ObjectFilter::creature().with_keyword(Keyword::Flying);
        // Rule 120.4: one damage event, dealt to both at the same time.
        Effect::damage_at_once(
            Objects::This,
            vec![
                (
                    DamageTo::Players(PlayerRef::Controller),
                    twice_the_fliers(flier().you_control()),
                ),
                (
                    DamageTo::Players(PlayerRef::EachOpponent),
                    twice_the_fliers(flier().opponent_controls()),
                ),
            ],
        )
    })
}
