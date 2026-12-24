use crate::helpers::*;
use crate::ids::SURPRISE_DEPLOYMENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Surprise Deployment: Cast this spell only during combat.
// You may put a nonwhite creature card from your hand onto the battlefield. At the beginning of the next end step, return that creature to your hand. (Return it only if it's on the battlefield.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SURPRISE_DEPLOYMENT, "Surprise Deployment", "{3}{W}")
        .with_ability(Ability::CastOnly(Condition::DuringCombat {
            before_blockers: false,
        }))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    add_to_chosen: false,
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_hand()
                        .you_own()
                        .with_type(CardType::Creature)
                        .not_color(Color::White),
                    count: Amount::Fixed(1),
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }
                .named("entered"),
                // Rule 603.7c: that creature.
                at_next_end_step(Effect::ReturnToHand(Objects::named("entered"))),
            ]),
        )
}
