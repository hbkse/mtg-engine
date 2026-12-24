use crate::helpers::*;
use crate::ids::RIMESCALE_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rimescale Dragon: Flying
// {2}{S}: Tap target creature and put an ice counter on it. ({S} can be paid with one mana from a snow source.)
// Creatures with ice counters on them don't untap during their controllers' untap steps.
pub fn card() -> CardDefinition {
    let ice = || CounterKind::Named("ice".into());
    CardDefinition::creature(
        RIMESCALE_DRAGON,
        "Rimescale Dragon",
        "{5}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_supertype(Supertype::Snow)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{S}")],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                put_counters(Objects::Target(0), ice(), 1),
            ]),
        )
        .with_text("{2}{S}: Tap target creature and put an ice counter on it."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature().with_counter(ice()),
        restriction: Restriction::DoesntUntap,
    }))
}
