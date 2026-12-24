use crate::helpers::*;
use crate::ids::PART_IN_FRIENDSHIP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{
    Amount, CardDestination, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Part in Friendship: Whenever a nontoken creature you control dies, reveal cards from the top of your library until you reveal a creature card. If its mana value is less than or equal to the number of lands you control, put it onto the battlefield. Otherwise, put it into your hand. Put the rest on the bottom of your library in a random order. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    let lands = count(ObjectFilter::permanent().with_type(Land).you_control());
    let creature_card = || ObjectFilter::card_in_library().with_type(Creature);
    // The revealed creature card stays on top while the rest go to the
    // bottom (rule 701.20b: revealing doesn't move it), so it's then the
    // top card of the library.
    let revealed = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::enchantment(PART_IN_FRIENDSHIP, "Part in Friendship", "{4}{G}").with_ability(
        Ability::triggered_once_per_turn(
            Trigger::dies(creatures_you_control().token(false)),
            vec![],
            Effect::seq(vec![
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: creature_card(),
                    destination: CardDestination::Stay,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    count: None,
                    choose: None,
                },
                Effect::if_else(
                    Condition::Matches {
                        what: revealed(),
                        filter: creature_card().max_mana_value_amount(lands),
                    },
                    Effect::PutOntoBattlefield {
                        what: revealed(),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                    Effect::when(
                        Condition::Matches {
                            what: revealed(),
                            filter: creature_card(),
                        },
                        Effect::ReturnToHand(revealed()),
                    ),
                ),
            ]),
        )
        .with_text("Whenever a nontoken creature you control dies, reveal cards from the top of your library until you reveal a creature card. If its mana value is less than or equal to the number of lands you control, put it onto the battlefield. Otherwise, put it into your hand. Put the rest on the bottom of your library in a random order. This ability triggers only once each turn."),
    )
}
