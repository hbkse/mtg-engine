use crate::ids::VOLO_GUIDE_TO_MONSTERS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, SharedQuality};

// Volo, Guide to Monsters: Whenever you cast a creature spell that doesn't share a creature type with a creature you control or a creature card in your graveyard, copy that spell. (A copy of a creature spell becomes a token.)
pub fn card() -> CardDefinition {
    let mine = ObjectFilter::in_zone(FilterZone::Any)
        .with_type(CardType::Creature)
        .any_of(vec![
            ObjectFilter::creature().you_control(),
            ObjectFilter::card_in_graveyard().you_own(),
        ]);
    CardDefinition::creature(
        VOLO_GUIDE_TO_MONSTERS,
        "Volo, Guide to Monsters",
        "{2}{G}{U}",
        &["Human", "Wizard"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().with_type(CardType::Creature).with(
                    !Predicate::Shares {
                        quality: SharedQuality::CreatureType,
                        with: Box::new(mine),
                        same_controller: false,
                        with_each: false,
                    },
                ),
            ),
            vec![],
            Effect::copy_spell(Objects::Triggering),
        )
        .with_text("Whenever you cast a creature spell that doesn't share a creature type with a creature you control or a creature card in your graveyard, copy that spell."),
    )
}
