use crate::helpers::*;
use crate::ids::SYNDICATE_GUILDMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Syndicate Guildmage: {1}{W}, {T}: Tap target creature with power 4 or greater.
// {4}{B}, {T}: This creature deals 2 damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYNDICATE_GUILDMAGE,
        "Syndicate Guildmage",
        "{W}{B}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{1}{W}, {T}: Tap target creature with power 4 or greater."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{B}"), Cost::Tap],
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Player(ControllerFilter::Opponent),
                TargetFilter::Object(ObjectFilter::permanent().with_type(CardType::Planeswalker)),
            ]))],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("{4}{B}, {T}: This creature deals 2 damage to target opponent or planeswalker."),
    )
}
