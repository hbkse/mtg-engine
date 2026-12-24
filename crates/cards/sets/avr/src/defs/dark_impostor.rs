use crate::helpers::*;
use crate::ids::DARK_IMPOSTOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dark Impostor: {4}{B}{B}: Exile target creature and put a +1/+1 counter on this creature.
// This creature has all activated abilities of all creature cards exiled with it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARK_IMPOSTOR,
        "Dark Impostor",
        "{2}{B}",
        &["Vampire", "Assassin"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{B}{B}")],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::ExileWithSource(Objects::Target(0)),
                Effect::plus_one_counters_on_self(1),
            ]),
        )
        .with_text("{4}{B}{B}: Exile target creature and put a +1/+1 counter on this creature."),
    )
    .with_ability(Ability::Static(StaticAbility::has_abilities_of(
        ObjectFilter::card_in_exile()
            .with_type(CardType::Creature)
            .exiled_with_source(),
        false,
    )))
}
