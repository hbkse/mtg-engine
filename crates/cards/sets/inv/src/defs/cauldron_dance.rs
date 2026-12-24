use crate::helpers::*;
use crate::ids::CAULDRON_DANCE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cauldron Dance: Cast this spell only during combat.
// Return target creature card from your graveyard to the battlefield. That creature gains haste. Return it to your hand at the beginning of the next end step.
// You may put a creature card from your hand onto the battlefield. That creature gains haste. Its controller sacrifices it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CAULDRON_DANCE, "Cauldron Dance", "{4}{B}{R}")
        .with_ability(Ability::CastOnly(Condition::DuringCombat {
            before_blockers: false,
        }))
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
                // Rule 611.2a: no duration.
                gains_keyword_indefinitely(Objects::named("entered"), Keyword::Haste),
                // Rule 603.7c: that creature.
                at_next_end_step(Effect::ReturnToHand(Objects::named("entered"))),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("taken"),
                gains_keyword_indefinitely(Objects::named("taken"), Keyword::Haste),
                // "Its controller sacrifices it": whoever controls it then.
                at_next_end_step(Effect::sacrifice_by(
                    Objects::named("taken"),
                    PlayerRef::EachPlayer,
                )),
            ]),
        )
}
