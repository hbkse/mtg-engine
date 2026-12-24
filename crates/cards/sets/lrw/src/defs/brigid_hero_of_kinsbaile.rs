use crate::ids::BRIGID_HERO_OF_KINSBAILE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Brigid, Hero of Kinsbaile: First strike
// {T}: Brigid deals 2 damage to each attacking or blocking creature target player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIGID_HERO_OF_KINSBAILE,
        "Brigid, Hero of Kinsbaile",
        "{2}{W}{W}",
        &["Kithkin", "Archer"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().in_combat().controlled_by_target(0)),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("{T}: Brigid deals 2 damage to each attacking or blocking creature target player controls."),
    )
}
