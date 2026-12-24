use crate::ids::STRATA_SCYTHE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Strata Scythe: Imprint — When this Equipment enters, search your library for a land card, exile it, then shuffle.
// Equipped creature gets +1/+1 for each land on the battlefield with the same name as the exiled card.
// Equip {3}
pub fn card() -> CardDefinition {
    let same_name_lands = || {
        ObjectFilter::permanent().with_type(CardType::Land).shares(
            SharedQuality::Name,
            ObjectFilter::card_in_exile().exiled_with_source(),
        )
    };
    let amount = || Amount::Aggregate {
        over: Objects::Matching(same_name_lands()),
        what: Aggregate::Count,
    };
    CardDefinition::equipment(STRATA_SCYTHE, "Strata Scythe", "{3}", "{3}")
        .with_ability(
            Ability::when_enters(Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Land),
                1,
                CardDestination::ExileWithSource,
            ))
            .with_text("Imprint — When this Equipment enters, search your library for a land card, exile it, then shuffle."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: amount(),
            toughness: amount(),
        }))
}
