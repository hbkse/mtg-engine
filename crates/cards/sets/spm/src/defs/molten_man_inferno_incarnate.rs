use crate::helpers::*;
use crate::ids::MOLTEN_MAN_INFERNO_INCARNATE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Molten Man, Inferno Incarnate: When Molten Man enters, search your library for a basic Mountain card, put it onto the battlefield tapped, then shuffle.
// Molten Man gets +1/+1 for each Mountain you control.
// When Molten Man leaves the battlefield, sacrifice a land.
pub fn card() -> CardDefinition {
    let mountains = count(ObjectFilter::permanent().subtype("Mountain").you_control());
    CardDefinition::creature(
        MOLTEN_MAN_INFERNO_INCARNATE,
        "Molten Man, Inferno Incarnate",
        "{2}{R}",
        &["Elemental", "Villain"],
        0,
        0,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::search_library(ObjectFilter::basic_land_card_in_library().subtype("Mountain"), 1, CardDestination::BattlefieldTapped),
        )
        .with_text("When Molten Man enters, search your library for a basic Mountain card, put it onto the battlefield tapped, then shuffle."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: mountains.clone(),
        toughness: mountains,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent().with_type(Land),
                count: Amount::Fixed(1),
            },
        )
        .with_text("When Molten Man leaves the battlefield, sacrifice a land."),
    )
}
