use crate::helpers::*;
use crate::ids::DRAGONS_SMILE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dragon's Smile: Flying
// Once during each of your turns, you may pay {0} rather than pay the mana cost for a spell you cast from exile.
// Whenever Dragon's Smile deals combat damage to a player, that player exiles that many cards from the top of their library. You may play those cards this turn.
// Crew 3
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DRAGONS_SMILE, "Dragon's Smile", "{5}{R}{R}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 5)
        .with_keywords(&[Keyword::Flying])
        // Rule 118.9: {0} is an alternative cost, not "without paying its mana cost".
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::SpellAlternativeCost {
                spells: ObjectFilter::card_in_exile(),
                cost: cost("{0}"),
                once_each_turn: true,
                casters: Who::You,
                x_is: None,
                other: vec![],
                as_though_flash: false,
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Triggering,
                        count: Box::new(Amount::EventAmount),
                    })
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: false,
                        terms: Default::default(),
                    },
                ]),
            )
            .with_text("Whenever Dragon's Smile deals combat damage to a player, that player exiles that many cards from the top of their library. You may play those cards this turn."),
        )
        .with_ability(Ability::crew(3))
}
