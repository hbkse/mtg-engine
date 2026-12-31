use crate::helpers::*;
use crate::ids::VARINA_LICH_QUEEN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Varina, Lich Queen: Whenever you attack with one or more Zombies, draw that many cards, then discard that many cards. You gain that much life.
// {2}, Exile two cards from your graveyard: Create a tapped 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VARINA_LICH_QUEEN, "Varina, Lich Queen", "{1}{W}{U}{B}", &["Zombie", "Wizard"], 4, 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                // Rule 603.2c: once for the declaration; "that many" is the
                // number of Zombies in it, fixed then (the ruling).
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::Attacked)
                        .object(ObjectFilter::permanent().subtype("Zombie").you_control()),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::EventAmount,
                    },
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: Some(Amount::EventAmount),
                    },
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::EventAmount,
                    },
                ]),
            )
            .with_text("Whenever you attack with one or more Zombies, draw that many cards, then discard that many cards. You gain that much life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::exile_cards(ObjectFilter::card_in_graveyard().you_own(), 2)],
                vec![],
                Effect::create_tokens(token("c18", token_ids::ZOMBIE_2_2_BLACK), 1).tokens_tapped(),
            )
            .with_text("{2}, Exile two cards from your graveyard: Create a tapped 2/2 black Zombie creature token."),
        )
}
