use crate::helpers::*;
use crate::ids::GREYMOND_AVACYNS_STALWART;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Greymond, Avacyn's Stalwart: As Greymond enters, choose two abilities from among first strike, vigilance, and lifelink.
// Humans you control have each of the chosen abilities.
// As long as you control four or more Humans, Humans you control get +2/+2.
pub fn card() -> CardDefinition {
    let humans = || ObjectFilter::permanent().you_control().subtype("Human");
    let chosen = Ability::as_enters_choose_abilities(
        2,
        &[Keyword::FirstStrike, Keyword::Vigilance, Keyword::Lifelink],
        humans(),
    );
    let card = CardDefinition::creature(
        GREYMOND_AVACYNS_STALWART,
        "Greymond, Avacyn's Stalwart",
        "{2}{W}{W}",
        &["Human", "Soldier"],
        3,
        4,
    )
    .legendary();
    chosen
        .into_iter()
        .fold(card, CardDefinition::with_ability)
        .with_ability(Ability::as_long_as(
            control_at_least(humans(), 4),
            StaticAbility::ModifyPowerToughness {
                filter: humans(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ))
}
