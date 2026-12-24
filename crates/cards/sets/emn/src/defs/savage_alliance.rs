use crate::ids::SAVAGE_ALLIANCE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Savage Alliance: Escalate {1} (Pay this cost for each mode chosen beyond the first.)
// Choose one or more —
// • Creatures target player controls gain trample until end of turn.
// • Savage Alliance deals 2 damage to target creature.
// • Savage Alliance deals 1 damage to each creature target opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SAVAGE_ALLIANCE, "Savage Alliance", "{2}{R}")
        .modal_choose(
            3,
            false,
            vec![
                (
                    vec![TargetSpec::player()],
                    Effect::gain_keyword(
                        Objects::Matching(
                            ObjectFilter::creature()
                                .controlled_by(ControllerFilter::TargetPlayer(0)),
                        ),
                        Keyword::Trample,
                    ),
                ),
                (vec![TargetSpec::creature()], Effect::damage(2, 0)),
                (
                    vec![TargetSpec::opponent()],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Each(
                            ObjectFilter::creature()
                                .controlled_by(ControllerFilter::TargetPlayer(0)),
                        ),
                        amount: Amount::Fixed(1),
                    },
                ),
            ],
        )
        .choosing_at_least(1)
        .escalate("{1}")
}
