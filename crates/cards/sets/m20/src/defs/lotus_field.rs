use crate::helpers::*;
use crate::ids::LOTUS_FIELD;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Hexproof};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Lotus Field: Hexproof
// This land enters tapped.
// When this land enters, sacrifice two lands.
// {T}: Add three mana of any one color.
pub fn card() -> CardDefinition {
    CardDefinition::land(LOTUS_FIELD, "Lotus Field")
        .with_keywords(&[Hexproof])
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::when_enters(Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                count: Amount::Fixed(2),
            })
            .with_text("When this land enters, sacrifice two lands."),
        )
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 3,
            }),
        ))
}
