use crate::ids::DOMINEERING_WILL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Domineering Will: Target player gains control of up to three target nonattacking creatures until end of turn. Untap those creatures. They block this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DOMINEERING_WILL, "Domineering Will", "{3}{U}").spell(
        vec![
            TargetSpec::player(),
            TargetSpec::object(
                ObjectFilter::creature().with(Predicate::Not(Box::new(Predicate::Attacking))),
            )
            .up_to(Amount::Fixed(3)),
        ],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::EachTarget,
                player: PlayerRef::Target(0),
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::EachTarget),
            Effect::restrict(Objects::EachTarget, Restriction::BlocksIfAble),
        ]),
    )
}
