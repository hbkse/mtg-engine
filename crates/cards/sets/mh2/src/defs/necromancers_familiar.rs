use crate::helpers::*;
use crate::ids::NECROMANCERS_FAMILIAR;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Necromancer's Familiar: Flying
// Hellbent — This creature has lifelink as long as you have no cards in hand.
// {B}, Discard a card: This creature gains indestructible until end of turn. Tap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NECROMANCERS_FAMILIAR,
        "Necromancer's Familiar",
        "{3}{B}",
        &["Bird", "Spirit"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(self_static(
        hellbent(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Lifelink)),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::DiscardCard],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
                Effect::Tap(Objects::This),
            ]),
        )
        .with_text(
            "{B}, Discard a card: This creature gains indestructible until end of turn. Tap it.",
        ),
    )
}
