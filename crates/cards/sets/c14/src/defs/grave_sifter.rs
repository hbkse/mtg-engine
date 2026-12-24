use crate::ids::GRAVE_SIFTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Grave Sifter: When this creature enters, each player chooses a creature type and returns any number of cards of that type from their graveyard to their hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRAVE_SIFTER, "Grave Sifter", "{5}{G}", &["Elemental", "Beast"], 5, 7).with_ability(
    // Rule 101.4: the active player makes their choices (the type, then the
    // cards), then the other; the cards return at the same time. The type is
    // the one that player just chose.
    Ability::when_enters(Effect::seq(vec![
        Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            effect: Box::new(Effect::seq(vec![
                Effect::ChosenBy {
                    chooser: PlayerRef::ThatPlayer,
                    effect: Box::new(Effect::ChooseCreatureType),
                },
                Effect::choose_any_number(
                    PlayerRef::ThatPlayer,
                    ObjectFilter::card_in_graveyard()
                        .controlled_by_that_player()
                        .chosen_type(),
                )
                .joining("returned"),
            ])),
        },
        Effect::ReturnToHand(Objects::named("returned")),
    ]))
    .with_text("When this creature enters, each player chooses a creature type and returns any number of cards of that type from their graveyard to their hand."),
)
}
