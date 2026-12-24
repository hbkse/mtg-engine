use crate::helpers::*;
use crate::ids::ASTRAL_SLIDE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Astral Slide: Whenever a player cycles a card, you may exile target creature. If you do, return that card to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ASTRAL_SLIDE, "Astral Slide", "{2}{W}").with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Cycled)),
            vec![TargetSpec::creature()],
            may(Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                at_next_end_step(return_under_owners_control(Objects::named("exiled"))),
            ])),
        )
        .with_text("Whenever a player cycles a card, you may exile target creature. If you do, return that card to the battlefield under its owner's control at the beginning of the next end step."),
    )
}
