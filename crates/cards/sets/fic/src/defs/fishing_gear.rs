use crate::helpers::*;
use crate::ids::FISHING_GEAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Fishing Gear: Whenever equipped creature deals combat damage to a player, exile the top card of that player's library. If it's a permanent card, you may put it onto the battlefield under your control. If you don't, create a 1/1 blue Fish creature token.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(FISHING_GEAR, "Fishing Gear", "{3}", "{2}").with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Triggering,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("exiled"),
                        filter: permanent_card(FilterZone::Exile),
                    },
                    Effect::Optional {
                        effect: Box::new(
                            Effect::put_onto_battlefield(Objects::named("exiled")).named("entered"),
                        ),
                    },
                ),
                // "If you don't": whatever the reason (declined, not a
                // permanent card, an Aura with nothing to enchant).
                Effect::when(
                    Condition::Not(Box::new(Condition::Matches {
                        what: Objects::named("entered"),
                        filter: ObjectFilter::permanent(),
                    })),
                    Effect::create_tokens(token("fic", token_ids::FISH_1_1_BLUE), 1),
                ),
            ]),
        )
        .with_text("Whenever equipped creature deals combat damage to a player, exile the top card of that player's library. If it's a permanent card, you may put it onto the battlefield under your control. If you don't, create a 1/1 blue Fish creature token."),
    )
}
