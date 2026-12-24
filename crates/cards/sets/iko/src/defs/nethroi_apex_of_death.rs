use crate::helpers::*;
use crate::ids::NETHROI_APEX_OF_DEATH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nethroi, Apex of Death: Mutate {4}{G/W}{B}{B} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Deathtouch, lifelink
// Whenever this creature mutates, return any number of target creature cards with total power 10 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NETHROI_APEX_OF_DEATH,
        "Nethroi, Apex of Death",
        "{2}{W}{B}{G}",
        &["Cat", "Nightmare", "Beast"],
        5,
        5,
    )
    .legendary()
    .mutate("{4}{G/W}{B}{B}")
    .with_keywords(&[Keyword::Deathtouch, Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![
                TargetSpec::object(creature_card_in_your_graveyard())
                    .any_number()
                    .together(Together::TotalPowerAtMost(Amount::Fixed(10))),
            ],
            Effect::put_onto_battlefield(Objects::EachTarget),
        )
        .with_text("Whenever this creature mutates, return any number of target creature cards with total power 10 or less from your graveyard to the battlefield."),
    )
}
