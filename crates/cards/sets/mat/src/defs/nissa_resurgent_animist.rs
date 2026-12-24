use crate::helpers::*;
use crate::ids::NISSA_RESURGENT_ANIMIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, Condition, Effect, ManaProduce, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Nissa, Resurgent Animist: Landfall — Whenever a land you control enters, add one mana of any color. Then if this is the second time this ability has resolved this turn, reveal cards from the top of your library until you reveal an Elf or Elemental card. Put that card into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NISSA_RESURGENT_ANIMIST,
        "Nissa, Resurgent Animist",
        "{2}{G}",
        &["Elf", "Scout"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        // Rule 605.1b: a triggered ability that adds mana isn't a mana
        // ability; it uses the stack.
        Ability::triggered(
            landfall(),
            vec![],
            Effect::seq(vec![
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                }),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::ThisAbilityResolutionsThisTurn,
                        n: 2,
                    },
                    Effect::RevealUntil {
                        player: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_library()
                            .subtype("Elf")
                            .subtype("Elemental"),
                        destination: CardDestination::Hand,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        count: None,
                        choose: None,
                    },
                ),
            ]),
        )
        .with_text("Landfall — Whenever a land you control enters, add one mana of any color. Then if this is the second time this ability has resolved this turn, reveal cards from the top of your library until you reveal an Elf or Elemental card. Put that card into your hand and the rest on the bottom of your library in a random order."),
    )
}
