use crate::helpers::*;
use crate::ids::FESTIVAL_OF_EMBERS;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Festival of Embers: During your turn, you may cast instant and sorcery spells from your graveyard by paying 1 life in addition to their other costs.
// If a card or token would be put into your graveyard from anywhere, exile it instead.
// {1}{R}: Sacrifice this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FESTIVAL_OF_EMBERS, "Festival of Embers", "{4}{R}")
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: instant_or_sorcery_in_your_graveyard(),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: Some(Condition::YourTurn),
            additional_costs: vec![Cost::PayLife(1)],
            life_for_mana_value: false,
        }))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).you_own(),
            },
            instead: Instead::Exile,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}")],
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("{1}{R}: Sacrifice this enchantment."),
        )
}
