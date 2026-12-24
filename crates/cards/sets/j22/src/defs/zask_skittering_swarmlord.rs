use crate::helpers::*;
use crate::ids::ZASK_SKITTERING_SWARMLORD;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zask, Skittering Swarmlord: You may play lands and cast Insect spells from your graveyard.
// Whenever another Insect you control dies, put it on the bottom of its owner's library, then mill two cards. (Put the top two cards of your library into your graveyard.)
// {1}{B/G}: Target Insect gets +1/+0 and gains deathtouch until end of turn. ({B/G} can be paid with either {B} or {G}.)
pub fn card() -> CardDefinition {
    let play_from_graveyard = |filter: ObjectFilter, cast_only: bool| {
        Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter,
            cast_only,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        })
    };
    let yours = || ObjectFilter::card_in_graveyard().you_own();
    CardDefinition::creature(ZASK_SKITTERING_SWARMLORD, "Zask, Skittering Swarmlord", "{3}{G}{G}", &["Insect"], 5, 5)
        .legendary()
        // Rules 305.1 / 601.3.
        .with_ability(play_from_graveyard(yours().with_type(CardType::Land), false))
        .with_ability(play_from_graveyard(yours().subtype("Insect"), true))
        .with_ability(Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().subtype("Insect").you_control().other()),
            vec![],
            Effect::seq(vec![
                Effect::PutIntoLibrary { what: Objects::Triggering, position: LibraryPosition::Bottom },
                Effect::Mill { player: PlayerRef::Controller, count: Amount::Fixed(2) },
            ]),
        ).with_text("Whenever another Insect you control dies, put it on the bottom of its owner's library, then mill two cards."))
        .with_ability(Ability::activated(
            vec![mana("{1}{B/G}")],
            vec![TargetSpec::object(ObjectFilter::permanent().subtype("Insect"))],
            pump_and_grant(Objects::Target(0), 1, 0, Keyword::Deathtouch),
        ).with_text("{1}{B/G}: Target Insect gets +1/+0 and gains deathtouch until end of turn."))
}
