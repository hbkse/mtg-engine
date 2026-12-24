use crate::helpers::*;
use crate::ids::CHAMPION_OF_WITS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// When this creature enters, you may draw cards equal to its power. If you do, discard two cards.
// Eternalize {5}{U}{U} ({5}{U}{U}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Snake Wizard with no mana cost. Eternalize only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAMPION_OF_WITS,
        "Champion of Wits",
        "{2}{U}",
        &["Snake", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
                    },
                    discard(2),
                ])),
            },
        )
        .with_text("When this creature enters, you may draw cards equal to its power. If you do, discard two cards."),
    )
    .with_ability(Ability::eternalize("{5}{U}{U}"))
}
