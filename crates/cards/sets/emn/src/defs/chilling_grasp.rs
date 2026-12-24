use crate::ids::CHILLING_GRASP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Chilling Grasp: Tap up to two target creatures. Those creatures don't untap during their controller's next untap step.
// Madness {3}{U} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHILLING_GRASP, "Chilling Grasp", "{2}{U}")
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::Tap(Objects::EachTarget),
                Effect::doesnt_untap_during_next_untap_step(Objects::EachTarget, None),
            ]),
        )
        .with_ability(Ability::madness("{3}{U}"))
}
