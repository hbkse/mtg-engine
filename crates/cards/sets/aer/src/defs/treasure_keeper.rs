use crate::ids::TREASURE_KEEPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Treasure Keeper: When this creature dies, reveal cards from the top of your library until you reveal a nonland card with mana value 3 or less. You may cast that card without paying its mana cost. Put all revealed cards not cast this way on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TREASURE_KEEPER, "Treasure Keeper", "{4}", &["Construct"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_dies(Effect::seq(vec![
                // Rules 701.20a / 608.2c: every revealed card stays put
                // until the end, as `Objects::named("all revealed")`.
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library()
                        .not_type(CardType::Land)
                        .max_mana_value(3),
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    count: None,
                    choose: None,
                }.named("revealed"),
                Effect::may_cast(Objects::named("revealed"), true),
                // A card cast this way has left the library (400.7).
                Effect::PutIntoLibrary {
                    what: Objects::named("all revealed"),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]))
            .with_text("When this creature dies, reveal cards from the top of your library until you reveal a nonland card with mana value 3 or less. You may cast that card without paying its mana cost. Put all revealed cards not cast this way on the bottom of your library in a random order."),
        )
}
