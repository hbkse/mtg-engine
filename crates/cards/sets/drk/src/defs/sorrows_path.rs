use crate::helpers::*;
use crate::ids::SORROWS_PATH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sorrow's Path: {T}: Choose two target blocking creatures controlled by the same opponent. If each of those creatures could block all creatures that the other is blocking, remove both of them from combat. Each one then blocks all creatures the other was blocking.
// Whenever this land becomes tapped, it deals 2 damage to you and each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(SORROWS_PATH, "Sorrow's Path")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![
                    TargetSpec::object(ObjectFilter::creature().is_blocking().opponent_controls()),
                    TargetSpec::object(
                        ObjectFilter::creature()
                            .is_blocking()
                            .opponent_controls()
                            .controlled_by_target_or_its_controller(0),
                    ),
                ],
                Effect::ExchangeBlocks(Objects::EachTarget),
            )
            .with_text("{T}: Choose two target blocking creatures controlled by the same opponent. If each of those creatures could block all creatures that the other is blocking, remove both of them from combat. Each one then blocks all creatures the other was blocking."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::becomes_tapped(ObjectFilter::attached_self()),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Several(vec![
                        DamageTo::Players(PlayerRef::Controller),
                        DamageTo::Each(creatures_you_control()),
                    ]),
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("Whenever this land becomes tapped, it deals 2 damage to you and each creature you control."),
        )
}
