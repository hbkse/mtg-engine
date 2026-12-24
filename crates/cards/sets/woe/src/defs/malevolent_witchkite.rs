use crate::ids::MALEVOLENT_WITCHKITE;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Malevolent Witchkite: Flying
// When this creature enters, sacrifice any number of artifacts, enchantments, and/or tokens, then draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MALEVOLENT_WITCHKITE,
        "Malevolent Witchkite",
        "{4}{B}{B}",
        &["Dragon", "Warlock"],
        5,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::choose_any_number(
                PlayerRef::Controller,
                ObjectFilter::permanent()
                    .any_of(vec![
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                        ObjectFilter::permanent().with_type(CardType::Enchantment),
                        ObjectFilter::permanent().token(true),
                    ])
                    .you_control(),
            ).named("chosen"),
            Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::named("sacrificed"),
            },
        ]))
        .with_text("When this creature enters, sacrifice any number of artifacts, enchantments, and/or tokens, then draw that many cards."),
    )
}
