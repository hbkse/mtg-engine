use crate::ids::FOUL_SPIRIT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Foul Spirit: Flying
// When this creature enters, sacrifice a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FOUL_SPIRIT, "Foul Spirit", "{2}{B}", &["Spirit"], 3, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::permanent().with_type(CardType::Land),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("When this creature enters, sacrifice a land."),
        )
}
