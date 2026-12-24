use crate::helpers::*;
use crate::ids::FEATHER_THE_REDEEMED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Feather, the Redeemed: Flying
// Whenever you cast an instant or sorcery spell that targets a creature you control, exile that card instead of putting it into your graveyard as it resolves. If you do, return it to your hand at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEATHER_THE_REDEEMED,
        "Feather, the Redeemed",
        "{R}{W}{W}",
        &["Angel"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Rules 608.2n / 614.1a / 603.7.
        Ability::triggered(
            Trigger::you_cast(
                instant_or_sorcery_spell().targeting(ObjectFilter::creature().you_control()),
            ),
            vec![],
            Effect::ExileAsItResolves {
                spells: Objects::Triggering,
                counters: vec![],
                plotted: false,
                optional: false,
                if_you_do: Some(Box::new(Effect::delayed(
                    DelayedAt::NextEndStep,
                    Effect::ReturnToHand(Objects::named("exiled")),
                ))),
            },
        )
        .with_text("Whenever you cast an instant or sorcery spell that targets a creature you control, exile that card instead of putting it into your graveyard as it resolves. If you do, return it to your hand at the beginning of the next end step."),
    )
}
