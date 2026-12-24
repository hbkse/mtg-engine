use crate::helpers::*;
use crate::ids::ASTRAL_DRIFT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Astral Drift: Whenever you cycle this card or cycle another card while this enchantment is on the battlefield, you may exile target creature. If you do, return that card to the battlefield under its owner's control at the beginning of the next end step.
// Cycling {2}{W} ({2}{W}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ASTRAL_DRIFT, "Astral Drift", "{2}{W}")
        .with_ability(
            Ability::triggered(
                // Rule 702.29c: cycling this card triggers it from wherever the card
                // ends up; cycling another only while this is on the battlefield.
                Trigger::AnyOf(vec![Trigger::CycleThis, you_cycle()]),
                vec![TargetSpec::creature()],
                may(Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    at_next_end_step(return_under_owners_control(Objects::named("exiled"))),
                ])),
            )
            .with_text("Whenever you cycle this card or cycle another card while this enchantment is on the battlefield, you may exile target creature. If you do, return that card to the battlefield under its owner's control at the beginning of the next end step."),
        )
        .with_ability(Ability::cycling("{2}{W}"))
}
