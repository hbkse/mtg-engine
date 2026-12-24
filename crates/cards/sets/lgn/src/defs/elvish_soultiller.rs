use crate::ids::ELVISH_SOULTILLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Elvish Soultiller: When this creature dies, choose a creature type. Shuffle all creature cards of that type from your graveyard into your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_SOULTILLER,
        "Elvish Soultiller",
        "{3}{G}{G}",
        &["Elf", "Mutant"],
        5,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCreatureType,
                Effect::PutIntoLibrary {
                    what: Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Creature)
                            .you_own()
                            .chosen_type(),
                    ),
                    position: LibraryPosition::Shuffled,
                },
            ]),
        )
        .with_text("When this creature dies, choose a creature type. Shuffle all creature cards of that type from your graveyard into your library."),
    )
}
