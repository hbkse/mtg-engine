use crate::helpers::*;
use crate::ids::SCAVENGER_GROUNDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Scavenger Grounds: {T}: Add {C}.
// {2}, {T}, Sacrifice a Desert: Exile all graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::land(SCAVENGER_GROUNDS, "Scavenger Grounds")
        .with_subtypes(&["Desert"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent().subtype("Desert").you_control(),
                    ),
                ],
                vec![],
                Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard())),
            )
            .with_text("{2}, {T}, Sacrifice a Desert: Exile all graveyards."),
        )
}
