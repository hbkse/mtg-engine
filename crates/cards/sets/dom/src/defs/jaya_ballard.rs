use crate::helpers::*;
use crate::ids::JAYA_BALLARD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Jaya Ballard: +1: Add {R}{R}{R}. Spend this mana only to cast instant or sorcery spells.
// +1: Discard up to three cards, then draw that many cards.
// −8: You get an emblem with "You may cast instant and sorcery spells from your graveyard. If a spell cast this way would be put into your graveyard, exile it instead."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(JAYA_BALLARD, "Jaya Ballard", "{2}{R}{R}{R}", "Jaya", 5)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![ManaType::Red, ManaType::Red, ManaType::Red]),
                    restriction: Some(instant_and_sorcery_mana()),
                    rider: None,
                    persistent: false,
                },
            )
            .with_text("+1: Add {R}{R}{R}. Spend this mana only to cast instant or sorcery spells."),
        )
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::seq(vec![
                    Effect::DiscardAnyNumber {
                        player: PlayerRef::Controller,
                        max: Some(Amount::Fixed(3)),
                    }.named("discarded"),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::named("discarded"),
                    },
                ]),
            )
            .with_text("+1: Discard up to three cards, then draw that many cards."),
        )
        .with_ability(
            Ability::loyalty(
                -8,
                vec![],
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::Static(StaticAbility::MayPlay {
                        exiled_instead_of_graveyard: true,
                        filter: instant_or_sorcery_in_your_graveyard(),
                        cast_only: true,
                        free: false,
                        once_per_type: false,
                        condition: None,
                        additional_costs: vec![],
                        life_for_mana_value: false,
                    })],
                },
            )
            .with_text("−8: You get an emblem with \"You may cast instant and sorcery spells from your graveyard. If a spell cast this way would be put into your graveyard, exile it instead.\""),
        )
}
