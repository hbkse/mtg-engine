use crate::ids::WATERSPOUT_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Waterspout Elemental: Kicker {U} (You may pay an additional {U} as you cast this spell.)
// Flying
// When this creature enters, if it was kicked, return all other creatures to their owners' hands and you skip your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WATERSPOUT_ELEMENTAL, "Waterspout Elemental", "{3}{U}{U}", &["Elemental"], 3, 4)
        .with_ability(Ability::kicker("{U}"))
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::Kicked,
                vec![],
                Effect::seq(vec![
                    Effect::ReturnToHand(Objects::Matching(ObjectFilter::creature().other())),
                    Effect::SkipTurns {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(1),
                    },
                ]),
            )
            .with_text("When this creature enters, if it was kicked, return all other creatures to their owners' hands and you skip your next turn."),
        )
}
