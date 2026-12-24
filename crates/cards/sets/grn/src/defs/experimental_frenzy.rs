use crate::helpers::*;
use crate::ids::EXPERIMENTAL_FRENZY;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Experimental Frenzy: You may look at the top card of your library any time.
// You may play lands and cast spells from the top of your library.
// You can't play lands or cast spells from your hand.
// {3}{R}: Destroy this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EXPERIMENTAL_FRENZY, "Experimental Frenzy", "{3}{R}")
        .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
        .with_ability(Ability::Static(StaticAbility::may_play(
            ObjectFilter::card_in_library()
                .you_control()
                .top_of_library(),
        )))
        .with_ability(Ability::Static(StaticAbility::cant_play_lands_from(
            Who::You,
            FilterZone::Hand,
        )))
        .with_ability(Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().with(Predicate::CastFromHand),
            casters: Who::You,
        }))
        .with_ability(
            Ability::activated(vec![mana("{3}{R}")], vec![], Effect::Destroy(Objects::This))
                .with_text("{3}{R}: Destroy this enchantment."),
        )
}
