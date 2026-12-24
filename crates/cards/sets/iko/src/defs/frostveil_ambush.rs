use crate::ids::FROSTVEIL_AMBUSH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Frostveil Ambush: Tap up to two target creatures. Those creatures don't untap during their controller's next untap step.
// Cycling {1}
pub fn card() -> CardDefinition {
    CardDefinition::instant(FROSTVEIL_AMBUSH, "Frostveil Ambush", "{3}{U}{U}")
        .with_ability(Ability::cycling("{1}"))
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::Tap(Objects::EachTarget),
                Effect::doesnt_untap_during_next_untap_step(Objects::EachTarget, None),
            ]),
        )
}
