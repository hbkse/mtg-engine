use crate::helpers::*;
use crate::ids::MEEK_ATTACK;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Meek Attack: {1}{R}: You may put a creature card with total power and toughness 5 or less from your hand onto the battlefield. That creature gains haste. At the beginning of the next end step, sacrifice that creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MEEK_ATTACK, "Meek Attack", "{2}{R}").with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    add_to_chosen: false,
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_hand()
                        .you_own()
                        .with_type(Creature)
                        .max_power_plus_toughness(5),
                    count: Amount::Fixed(1),
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }.named("entered"),
                // No duration: it has haste for as long as it's on the
                // battlefield (rule 611.2a).
                Effect::Continuous {
                    what: Objects::named("entered"),
                    kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(Haste))),
                    until_end_of_turn: false,
                },
                // Rule 603.7c: "that creature".
                at_next_end_step(Effect::sacrifice(Objects::named("entered"))),
            ]),
        )
        .with_text("{1}{R}: You may put a creature card with total power and toughness 5 or less from your hand onto the battlefield. That creature gains haste. At the beginning of the next end step, sacrifice that creature."),
    )
}
