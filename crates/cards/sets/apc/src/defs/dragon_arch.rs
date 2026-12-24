use crate::helpers::*;
use crate::ids::DRAGON_ARCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Dragon Arch: {2}, {T}: You may put a multicolored creature card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DRAGON_ARCH, "Dragon Arch", "{5}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand()
                    .with_type(CardType::Creature)
                    .multicolored(),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("{2}, {T}: You may put a multicolored creature card from your hand onto the battlefield."),
    )
}
