use crate::helpers::*;
use crate::ids::BLOODLINE_SHAMAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bloodline Shaman: {T}: Choose a creature type. Reveal the top card of your library. If that card is a creature card of the chosen type, put it into your hand. Otherwise, put it into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODLINE_SHAMAN,
        "Bloodline Shaman",
        "{1}{G}",
        &["Elf", "Wizard", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCreatureType,
                Effect::Reveal(top()),
                Effect::if_else(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library()
                            .with_type(CardType::Creature)
                            .chosen_type(),
                    },
                    Effect::ReturnToHand(top()),
                    Effect::PutIntoGraveyard(top()),
                ),
            ]),
        )
        .with_text("{T}: Choose a creature type. Reveal the top card of your library. If that card is a creature card of the chosen type, put it into your hand. Otherwise, put it into your graveyard."),
    )
}

fn top() -> Objects {
    Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    }
}
