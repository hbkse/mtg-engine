use crate::helpers::creatures_you_control;
use crate::ids::LONIS_CRYPTOZOOLOGIST;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lonis, Cryptozoologist: Whenever another nontoken creature you control enters, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// {T}, Sacrifice X Clues: Target opponent reveals the top X cards of their library. You may put a nonland permanent card with mana value X or less from among them onto the battlefield under your control. That player puts the rest on the bottom of their library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LONIS_CRYPTOZOOLOGIST, "Lonis, Cryptozoologist", "{G}{U}", &["Snake", "Elf", "Scout"], 1, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().other().token(false)),
                vec![],
                Effect::investigate(),
            )
            .with_text("Whenever another nontoken creature you control enters, investigate."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    // Rules 107.3a / 601.2b: X announced as it's activated.
                    Cost::SacrificeX(ObjectFilter::permanent().subtype("Clue").you_control()),
                ],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    // Rule 701.20b: the revealed cards stay where they are.
                    Effect::call(
                        "revealed",
                        Objects::TopOfLibrary {
                            of: PlayerRef::Target(0),
                            count: Box::new(Amount::X),
                        },
                    ),
                    Effect::Reveal(Objects::named("revealed")),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Matching(
                            ObjectFilter::card_in_library().among(Objects::named("revealed")),
                        ),
                        // Rule 110.4a: the permanent types other than land.
                        filter: ObjectFilter::card_in_library()
                            .any_type(&[
                                CardType::Artifact,
                                CardType::Battle,
                                CardType::Creature,
                                CardType::Enchantment,
                                CardType::Planeswalker,
                            ])
                            .not_type(CardType::Land)
                            .max_mana_value_amount(Amount::X),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        together: vec![],
                    },
                ]),
            )
            .with_text("{T}, Sacrifice X Clues: Target opponent reveals the top X cards of their library. You may put a nonland permanent card with mana value X or less from among them onto the battlefield under your control. That player puts the rest on the bottom of their library in a random order."),
        )
}
