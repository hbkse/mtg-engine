use crate::ids::CHAIN_OF_SILENCE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chain of Silence: Prevent all damage target creature would deal this turn. That creature's controller may sacrifice a land of their choice. If the player does, they may copy this spell and may choose a new target for that copy.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHAIN_OF_SILENCE, "Chain of Silence", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            DamageShield::dealt_by(Objects::Target(0)).effect(),
            Effect::may_pay_to_copy_this_spell(
                PlayerRef::ControllerOfTarget(0),
                ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().with_type(CardType::Land),
                },
            ),
        ]),
    )
}
