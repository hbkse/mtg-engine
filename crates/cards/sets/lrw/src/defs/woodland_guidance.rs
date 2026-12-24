use crate::ids::WOODLAND_GUIDANCE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Woodland Guidance: Return target card from your graveyard to your hand. Clash with an opponent. If you win, untap all Forests you control. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
// Exile Woodland Guidance.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WOODLAND_GUIDANCE, "Woodland Guidance", "{3}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().you_own(),
        )],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::clash(),
            Effect::when(
                Condition::won_clash(),
                Effect::Untap(Objects::Matching(
                    ObjectFilter::permanent().subtype("Forest").you_control(),
                )),
            ),
            // Rule 608.2n: exiled as it resolves, not put into the graveyard.
            Effect::exile(Objects::This),
        ]),
    )
}
