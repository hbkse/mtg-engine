use crate::helpers::*;
use crate::ids::PREDATORS_HOUR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};

// Predators' Hour: Until end of turn, creatures you control gain menace and "Whenever this creature deals combat damage to a player, exile the top card of that player's library face down. You may look at and play that card for as long as it remains exiled, and you may spend mana as though it were mana of any color to cast that spell."
pub fn card() -> CardDefinition {
    let steal = Ability::triggered(
        Trigger::this_deals_combat_damage_to_player(),
        vec![],
        Effect::seq(vec![
            Effect::ExileFaceDown(Objects::TopOfLibrary {
                of: PlayerRef::Triggering,
                count: Box::new(Amount::Fixed(1)),
            })
            .named("exiled"),
            // Rule 406.3: the ability lets its controller look at it.
            Effect::MayLookWhileExiled {
                what: Objects::named("exiled"),
                player: PlayerRef::Controller,
            },
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::WhileExiled,
                free: false,
                cast_only: false,
                terms: PlayTerms {
                    any_color: true,
                    ..Default::default()
                },
            },
        ]),
    )
    .with_text("Whenever this creature deals combat damage to a player, exile the top card of that player's library face down. You may look at and play that card for as long as it remains exiled, and you may spend mana as though it were mana of any color to cast that spell.");
    CardDefinition::sorcery(PREDATORS_HOUR, "Predators' Hour", "{1}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Menace),
            Effect::gain_ability(Objects::Matching(creatures_you_control()), steal),
        ]),
    )
}
