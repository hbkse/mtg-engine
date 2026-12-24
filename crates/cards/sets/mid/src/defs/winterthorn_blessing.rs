use crate::helpers::*;
use crate::ids::WINTERTHORN_BLESSING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Winterthorn Blessing: Put a +1/+1 counter on up to one target creature you control. Tap up to one target creature you don't control, and that creature doesn't untap during its controller's next untap step.
// Flashback {1}{G}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WINTERTHORN_BLESSING, "Winterthorn Blessing", "{G}{U}")
        .with_ability(Ability::flashback("{1}{G}{U}"))
        .spell(
            vec![
                TargetSpec::creature().you_control().optional(),
                TargetSpec::creature().opponent_controls().optional(),
            ],
            Effect::seq(vec![
                plus_counter(0),
                Effect::Tap(Objects::Target(1)),
                Effect::doesnt_untap_during_next_untap_step(Objects::Target(1), None),
            ]),
        )
}
