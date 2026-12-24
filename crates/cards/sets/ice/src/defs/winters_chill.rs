use crate::helpers::ice_age::snow_land;
use crate::helpers::*;
use crate::ids::WINTERS_CHILL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, DamageShield, DamageTo, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Winter's Chill: Cast this spell only during combat before blockers are declared.
// X can't be greater than the number of snow lands you control.
// Choose X target attacking creatures. For each of those creatures, its controller may pay {1} or {2}. If that player doesn't, destroy that creature at end of combat. If that player pays only {1}, prevent all combat damage that would be dealt to and dealt by that creature this combat.
pub fn card() -> CardDefinition {
    let pays = |mana: &str, then: Option<Effect>, otherwise: Effect| Effect::PayOrElse {
        payer: PlayerRef::ItsController,
        cost: ResolutionCost::Mana {
            mana: cost(mana),
            life: 0,
        },
        then: then.map(Box::new),
        otherwise: Some(Box::new(otherwise)),
    };
    let no_combat_damage = Effect::seq(vec![
        DamageShield::to(DamageTo::Each(ObjectFilter::creature().affected()))
            .combat()
            .effect(),
        DamageShield::dealt_by(Objects::Affected).combat().effect(),
    ]);
    CardDefinition::instant(WINTERS_CHILL, "Winter's Chill", "{X}{U}")
        .with_ability(
            // Rule 601.2b: judged with the X announced.
            Ability::CastOnly(Condition::All(vec![
                Condition::DuringCombat {
                    before_blockers: true,
                },
                Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(snow_land().you_control())),
                        Box::new(Amount::X),
                    ),
                    n: 0,
                },
            ])),
        )
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().attacking()).exactly(Amount::X)],
            Effect::ForEachObject {
                what: Objects::EachTarget,
                effect: Box::new(pays(
                    "{2}",
                    None,
                    pays(
                        "{1}",
                        Some(Effect::UntilEndOfCombat(Box::new(no_combat_damage))),
                        Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::Affected)),
                    ),
                )),
            },
        )
}
