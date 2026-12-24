use crate::helpers::*;
use crate::ids::VERDANT_EIDOLON;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::target::ObjectFilter;

// Verdant Eidolon: {G}, Sacrifice this creature: Add three mana of any one color.
// Whenever you cast a multicolored spell, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VERDANT_EIDOLON,
        "Verdant Eidolon",
        "{3}{G}",
        &["Spirit"],
        2,
        2,
    )
    .with_ability(mana_ability(
        vec![mana("{G}"), Cost::SacrificeThis],
        Effect::produce(ManaProduce::ChoiceCounted {
            options: all_colors(),
            count: Amount::Fixed(3),
        }),
    ))
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::casts(Who::You, ObjectFilter::spell().multicolored()),
            None,
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::This)),
            },
        )
        .with_text("Whenever you cast a multicolored spell, you may return this card from your graveyard to your hand."),
    )
}
