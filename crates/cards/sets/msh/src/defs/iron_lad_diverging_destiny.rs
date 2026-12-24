use crate::ids::IRON_LAD_DIVERGING_DESTINY;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Iron Lad, Diverging Destiny: Flying, vigilance
// You may look at the top card of your library any time.
// {T}: Reveal the top card of your library. If it's an artifact card, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRON_LAD_DIVERGING_DESTINY,
        "Iron Lad, Diverging Destiny",
        "{2}{U}",
        &["Human", "Hero"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Flying, Vigilance])
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::reveal_top(Amount::Fixed(1)),
                Effect::when(
                    Condition::Matches {
                        what: Objects::TopOfLibrary {
                            of: PlayerRef::Controller,
                            count: Box::new(Amount::Fixed(1)),
                        },
                        filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text(
            "{T}: Reveal the top card of your library. If it's an artifact card, draw a card.",
        ),
    )
}
