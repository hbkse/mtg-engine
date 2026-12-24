use crate::helpers::*;
use crate::ids::HOSTILITY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, PreventionAmount, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Hostility: Haste
// If a spell you control would deal damage to an opponent, prevent that damage. Create a 3/1 red Elemental Shaman creature token with haste for each 1 damage prevented this way.
// When Hostility is put into a graveyard from anywhere, shuffle it into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOSTILITY,
        "Hostility",
        "{3}{R}{R}{R}",
        &["Elemental", "Incarnation"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Haste])
    // Rules 615.5 / 609.7c: a spell is a source wherever it is.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: None,
        to_player: Some(Who::Opponent),
        from: Some(ObjectFilter::spell().you_control()),
        amount: PreventionAmount::All,
        then: Some(Box::new(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("lrw", token_ids::ELEMENTAL_SHAMAN).with_keywords(&[Keyword::Haste]),
            Amount::PreventedThisWay,
        ))),
    }))
    .with_ability(
        // Rule 113.6k: it triggers on the card in the graveyard, from
        // whatever zone it came.
        Ability::triggered_from_graveyard(
            Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Any),
            None,
            vec![],
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Shuffled,
            },
        )
        .with_text("When Hostility is put into a graveyard from anywhere, shuffle it into its owner's library."),
    )
}
