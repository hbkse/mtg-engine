use crate::helpers::*;
use crate::ids::DEATH_OR_GLORY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Death or Glory: Separate all creature cards in your graveyard into two piles. Exile the pile of an opponent's choice and return the other to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEATH_OR_GLORY, "Death or Glory", "{4}{W}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 700.3 / 700.3c: you separate them where they are; in a
            // two-player game "an opponent" is the other player (102.2).
            Effect::separate_piles(
                CardSource::Matching(creature_card_in_your_graveyard()),
                PlayerRef::EachOpponent,
                CardDestination::Stay,
                CardDestination::Stay,
            )
            .named("pile"),
            Effect::exile(Objects::named("pile")),
            Effect::put_onto_battlefield(Objects::Matching(
                creature_card_in_your_graveyard().other_than(Objects::named("pile")),
            )),
        ]),
    )
}
