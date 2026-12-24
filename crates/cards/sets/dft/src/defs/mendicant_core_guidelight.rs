use crate::helpers::*;
use crate::ids::MENDICANT_CORE_GUIDELIGHT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Mendicant Core, Guidelight: Mendicant Core's power is equal to the number of artifacts you control.
// Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// Max speed — Whenever you cast an artifact spell, you may pay {1}. If you do, copy it. (The copy becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MENDICANT_CORE_GUIDELIGHT,
        "Mendicant Core, Guidelight",
        "{W}{U}",
        &["Robot"],
        0,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .star_pt(true, false)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: artifacts_you_control(),
            toughness: Amount::Fixed(3),
        },
    ))
    .with_ability(Ability::start_your_engines())
    .with_ability(Ability::max_speed(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().with_type(CardType::Artifact),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::copy_spell_same_targets(
                    Objects::Triggering,
                ))),
                otherwise: None,
            },
        )
        .with_text(
            "Max speed — Whenever you cast an artifact spell, you may pay {1}. If you do, copy it.",
        ),
    ))
}
