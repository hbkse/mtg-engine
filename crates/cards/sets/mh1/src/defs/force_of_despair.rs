use crate::ids::FORCE_OF_DESPAIR;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Force of Despair: If it's not your turn, you may exile a black card from your hand rather than pay this spell's mana cost.
// Destroy all creatures that entered this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORCE_OF_DESPAIR, "Force of Despair", "{1}{B}{B}")
        .with_ability(crate::helpers::ice_age::pitch_on_others_turns(Color::Black))
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().entered_zone_this_turn(),
            )),
        )
}
