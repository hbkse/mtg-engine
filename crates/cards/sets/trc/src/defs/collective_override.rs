use crate::helpers::*;
use crate::ids::COLLECTIVE_OVERRIDE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Collective Override: Choose one. If you control a commander as you cast this spell, you may choose both instead.
// • Create a 1/1 colorless Borg artifact creature token for each attacking creature.
// • Draw a card for each attacking creature.
pub fn card() -> CardDefinition {
    let attacking = || count(ObjectFilter::creature().attacking());
    CardDefinition::instant(COLLECTIVE_OVERRIDE, "Collective Override", "{2}{W}{U}")
        .modal(vec![
            (
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("trc", token_ids::BORG),
                    attacking(),
                ),
            ),
            (
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: attacking(),
                },
            ),
        ])
        // Rules 700.2d / 601.2b: judged as the modes are chosen.
        .choosing_more_if(
            control_at_least(ObjectFilter::permanent().commander(), 1),
            1,
            2,
        )
}
