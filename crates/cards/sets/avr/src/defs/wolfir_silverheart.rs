use crate::ids::WOLFIR_SILVERHEART;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Wolfir Silverheart: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as this creature is paired with another creature, each of those creatures gets +4/+4.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOLFIR_SILVERHEART,
        "Wolfir Silverheart",
        "{3}{G}{G}",
        &["Wolf", "Warrior"],
        4,
        4,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_get(4, 4))
}
