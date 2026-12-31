use crate::helpers::*;
use crate::ids::UNRAVELING_MUMMY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Unraveling Mummy: {1}{W}: Target attacking Zombie gains lifelink until end of turn.
// {1}{B}: Target attacking Zombie gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNRAVELING_MUMMY,
        "Unraveling Mummy",
        "{1}{W}{B}",
        &["Zombie"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Zombie").attacking(),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
        )
        .with_text("{1}{W}: Target attacking Zombie gains lifelink until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Zombie").attacking(),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
        )
        .with_text("{1}{B}: Target attacking Zombie gains deathtouch until end of turn."),
    )
}
