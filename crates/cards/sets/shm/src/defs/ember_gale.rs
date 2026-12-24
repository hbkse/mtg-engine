use crate::ids::EMBER_GALE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ember Gale: Creatures target player controls can't block this turn. Ember Gale deals 1 damage to each white and/or blue creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EMBER_GALE, "Ember Gale", "{3}{R}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            // Rules 611.2c / 608.2h: a rule for the rest of the turn, so it
            // covers creatures that arrive later; the player is the target
            // chosen.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature().controlled_by_target(0),
                restriction: Restriction::CantBlock,
            })]),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(
                    ObjectFilter::creature()
                        .controlled_by_target(0)
                        .color(Color::White)
                        .color(Color::Blue),
                ),
                amount: Amount::Fixed(1),
            },
        ]),
    )
}
