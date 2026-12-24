use crate::helpers::*;
use crate::ids::MINAS_TIRITH_GARRISON;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Minas Tirith Garrison: Minas Tirith Garrison's power is equal to the number of cards in your hand.
// Whenever this creature attacks, you may tap any number of untapped Humans you control. Draw a card for each Human tapped this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MINAS_TIRITH_GARRISON, "Minas Tirith Garrison", "{3}{U}", &["Human", "Soldier"], 0, 5)
        .star_pt(true, false)
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: cards_in_your_hand(),
                toughness: Amount::Fixed(5),
            },
        ))
        .with_ability(
            Ability::when_attacks(Effect::seq(vec![
                Effect::TapAnyNumber {
                    filter: ObjectFilter::permanent().subtype("Human").you_control(),
                }
                .named("tapped"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("tapped"),
                },
            ]))
            .with_text("Whenever this creature attacks, you may tap any number of untapped Humans you control. Draw a card for each Human tapped this way."),
        )
}
