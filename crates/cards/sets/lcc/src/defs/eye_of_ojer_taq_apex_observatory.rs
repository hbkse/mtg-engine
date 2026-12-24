use crate::helpers::*;
use crate::ids::EYE_OF_OJER_TAQ_APEX_OBSERVATORY;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mechanics::craft;
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality, Together};

// Eye of Ojer Taq: {T}: Add one mana of any color.
// Craft with two that share a card type {6} ({6}, Exile this artifact, Exile the two from among other permanents you control and/or cards from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Apex Observatory: This artifact enters tapped. As it enters, choose a card type shared among two exiled cards used to craft it.
// {T}: The next spell you cast this turn of the chosen type can be cast without paying its mana cost.
pub fn card() -> CardDefinition {
    let mut together = craft::exactly(2);
    together.push(Together::Share(SharedQuality::CardType));
    CardDefinition::artifact(EYE_OF_OJER_TAQ_APEX_OBSERVATORY, "Eye of Ojer Taq", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(Ability::craft(
            "two that share a card type",
            ObjectFilter::in_zone(FilterZone::Any),
            together,
            "{6}",
        ))
        .with_back_face(
            CardDefinition::artifact(EYE_OF_OJER_TAQ_APEX_OBSERVATORY, "Apex Observatory", "")
                .with_ability(Ability::enters_tapped())
                .with_ability(Ability::Static(StaticAbility::AsEntersChooseSharedCardType {
                    of: ObjectFilter::used_to_craft_it(),
                }))
                .with_ability(
                    Ability::activated(
                        vec![Cost::Tap],
                        vec![],
                        // Rules 611.2f / 118.9: used up by the next such spell.
                        Effect::NextSpellThisTurn {
                            spells: ObjectFilter::spell().chosen_card_type(),
                            ability: Box::new(Ability::Static(
                                StaticAbility::cast_without_paying_mana_cost(
                                    ObjectFilter::spell(),
                                    Who::You,
                                ),
                            )),
                        },
                    )
                    .with_text("{T}: The next spell you cast this turn of the chosen type can be cast without paying its mana cost."),
                ),
        )
}
