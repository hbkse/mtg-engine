use crate::ids::DEAL_GONE_BAD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Deal Gone Bad: Target creature gets -3/-3 until end of turn. Target player mills three cards. (They put the top three cards of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEAL_GONE_BAD, "Deal Gone Bad", "{3}{B}").spell(
        vec![TargetSpec::creature(), TargetSpec::player()],
        Effect::seq(vec![
            Effect::pump(0, -3, -3),
            Effect::Mill {
                player: PlayerRef::Target(1),
                count: Amount::Fixed(3),
            },
        ]),
    )
}
