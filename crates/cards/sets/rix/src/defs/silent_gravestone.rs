use crate::helpers::*;
use crate::ids::SILENT_GRAVESTONE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Silent Gravestone: Cards in graveyards can't be the targets of spells or abilities.
// {4}, {T}: Exile this artifact and all cards from all graveyards. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SILENT_GRAVESTONE, "Silent Gravestone", "{1}")
        .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
            filter: ObjectFilter::card_in_graveyard(),
            spells: Some(ObjectFilter::spell()),
            abilities: Some(ObjectFilter::in_zone(FilterZone::Any)),
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::This),
                    Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard())),
                    Effect::draw(1),
                ]),
            )
            .with_text(
                "{4}, {T}: Exile this artifact and all cards from all graveyards. Draw a card.",
            ),
        )
}
