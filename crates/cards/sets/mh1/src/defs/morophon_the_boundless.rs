use crate::helpers::*;
use crate::ids::MOROPHON_THE_BOUNDLESS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Morophon, the Boundless: Changeling (This card is every creature type.)
// As Morophon enters, choose a creature type.
// Spells of the chosen type you cast cost {W}{U}{B}{R}{G} less to cast. This effect reduces only the amount of colored mana you pay.
// Other creatures you control of the chosen type get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOROPHON_THE_BOUNDLESS,
        "Morophon, the Boundless",
        "{7}",
        &["Shapeshifter"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Changeling])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
    .with_ability(Ability::Static(
        StaticAbility::cost_reduction_mana(ObjectFilter::spell().chosen_type(), "{W}{U}{B}{R}{G}")
            .reducing_only_colored_mana(),
    ))
    .with_ability(Ability::anthem(
        creatures_you_control().other().chosen_type(),
        1,
        1,
    ))
}
