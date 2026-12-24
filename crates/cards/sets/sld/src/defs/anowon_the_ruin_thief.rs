use crate::helpers::*;
use crate::ids::ANOWON_THE_RUIN_THIEF;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Anowon, the Ruin Thief: Other Rogues you control get +1/+1.
// Whenever one or more Rogues you control deal combat damage to a player, that player mills a card for each 1 damage dealt to them. If the player mills at least one creature card this way, you draw a card. (To mill a card, a player puts the top card of their library into their graveyard.)
pub fn card() -> CardDefinition {
    let rogues = || ObjectFilter::permanent().subtype("Rogue").you_control();
    let damage = || EventFilter::player_dealt_damage(Who::Any, Some(true)).source(rogues());
    CardDefinition::creature(
        ANOWON_THE_RUIN_THIEF,
        "Anowon, the Ruin Thief",
        "{2}{U}{B}",
        &["Vampire", "Rogue"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: rogues().other(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(damage()),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Triggering,
                    // Rule 603.2c: the damage your Rogues dealt together, in
                    // the combat damage step that triggered this.
                    count: Amount::SumEvents {
                        event: damage(),
                        window: Window::ThisStep,
                    },
                }
                .named("milled"),
                // Rule 701.17c: every card milled, wherever it went.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(CardType::Creature)
                                .among(Objects::named("milled")),
                        ),
                        n: 1,
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("Whenever one or more Rogues you control deal combat damage to a player, that player mills a card for each 1 damage dealt to them. If the player mills at least one creature card this way, you draw a card."),
    )
}
