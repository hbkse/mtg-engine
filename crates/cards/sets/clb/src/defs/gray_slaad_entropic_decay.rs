use crate::helpers::*;
use crate::ids::GRAY_SLAAD_ENTROPIC_DECAY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Gray Slaad: As long as there are four or more creature cards in your graveyard, this creature has menace and deathtouch.
// // Entropic Decay: Mill four cards. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    let with = |keyword: Keyword| {
        Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: count(creature_card_in_your_graveyard()),
                n: 4,
            },
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(keyword)),
            },
        )
    };
    CardDefinition::creature(
        GRAY_SLAAD_ENTROPIC_DECAY,
        "Gray Slaad",
        "{2}{B}",
        &["Frog", "Horror"],
        4,
        1,
    )
    .with_ability(with(Keyword::Menace))
    .with_ability(with(Keyword::Deathtouch))
    .with_adventure(
        CardDefinition::sorcery(GRAY_SLAAD_ENTROPIC_DECAY, "Entropic Decay", "{1}{B}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(4),
                },
            ),
    )
}
