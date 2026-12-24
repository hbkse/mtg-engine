use crate::helpers::*;
use crate::ids::TRANSCENDENT_ARCHAIC;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Transcendent Archaic: Vigilance
// Converge — When this creature enters, you may draw X cards, where X is the number of colors of mana spent to cast this spell. If you draw one or more cards this way, discard two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRANSCENDENT_ARCHAIC, "Transcendent Archaic", "{7}", &["Avatar"], 6, 6)
        .with_keywords(&[Vigilance])
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: colors_spent(),
                    }.named("drawn"),
                    // The number of cards actually drawn.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("drawn"),
                            n: 1,
                        },
                        Effect::Discard {
                            player: PlayerRef::Controller,
                            count: Some(Amount::Fixed(2)),
                        },
                    ),
                ])),
            })
            .with_text("Converge — When this creature enters, you may draw X cards, where X is the number of colors of mana spent to cast this spell. If you draw one or more cards this way, discard two cards."),
        )
}
