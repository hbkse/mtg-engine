use crate::ids::COWARD_KILLER;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, DamageTo, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, SharedQuality, TargetSpec};

// Coward // Killer
// Coward ({1}{R}, Sorcery): Target creature can't block this turn and becomes a Coward in addition to its other types until end of turn.
// Time travel.
// Killer ({2}{R}{R}, Sorcery): Killer deals 3 damage to target creature and each other creature that shares a creature type with it.
pub fn card() -> CardDefinition {
    let id = COWARD_KILLER;
    let the_target = || ObjectFilter::permanent().with(Predicate::IsTarget(0));
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Coward", "{1}{R}").spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::restrict(Objects::Target(0), Restriction::CantBlock),
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_subtypes: vec!["Coward".into()],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
                Effect::time_travel(),
            ]),
        ),
        CardDefinition::sorcery(id, "Killer", "{2}{R}{R}").spell(
            vec![TargetSpec::creature()],
            // One event: the target, whatever its types, and the others.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().any_of(vec![
                    the_target(),
                    ObjectFilter::permanent().shares(SharedQuality::CreatureType, the_target()),
                ])),
                amount: Amount::Fixed(3),
            },
        ),
    )
}
