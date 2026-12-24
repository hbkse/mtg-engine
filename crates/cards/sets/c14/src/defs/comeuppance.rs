use crate::helpers::*;
use crate::ids::COMEUPPANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Comeuppance: Prevent all damage that would be dealt to you and planeswalkers you control this turn by sources you don't control. If damage from a creature source is prevented this way, Comeuppance deals that much damage to that creature. If damage from a noncreature source is prevented this way, Comeuppance deals that much damage to the source's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COMEUPPANCE, "Comeuppance", "{3}{W}").spell(
        vec![],
        // Rules 615.1a / 615.9: one shield for you and your planeswalkers, from
        // sources you don't control as the damage would be dealt.
        DamageShield::to(DamageTo::Several(vec![
            DamageTo::Players(PlayerRef::Controller),
            DamageTo::Each(planeswalker().you_control()),
        ]))
        .from_sources(ObjectFilter::permanent().with(Predicate::Not(Box::new(
            Predicate::Controller(ControllerFilter::You),
        ))))
        // Rules 615.5 / 109.2c: for each source's damage, this spell (not that
        // source) deals that much noncombat damage.
        .then(Effect::if_else(
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::in_zone(FilterZone::Any)
                    .with(Predicate::Type(vec![CardType::Creature])),
            },
            Effect::DealDamage {
                from: Objects::This,
                to: That::Triggering.into(),
                amount: Amount::EventAmount,
            },
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::EventAmount,
            },
        ))
        .effect(),
    )
}
