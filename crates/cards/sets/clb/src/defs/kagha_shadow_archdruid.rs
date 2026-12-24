use crate::helpers::*;
use crate::ids::KAGHA_SHADOW_ARCHDRUID;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, FilterZone};

// Kagha, Shadow Archdruid: Whenever Kagha attacks, it gains deathtouch until end of turn. Mill two cards. (Put the top two cards of your library into your graveyard.)
// Once during each of your turns, you may play a land or cast a permanent spell from among cards in your graveyard that were put there from your library this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAGHA_SHADOW_ARCHDRUID,
        "Kagha, Shadow Archdruid",
        "{2}{B}{G}",
        &["Elf", "Druid"],
        1,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
        ]))
        .with_text(
            "Whenever Kagha attacks, it gains deathtouch until end of turn. Mill two cards.",
        ),
    )
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        filter: permanent_card(FilterZone::Graveyard)
            .you_own()
            .events_this_turn(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Library)
                    .to(FilterZone::Graveyard),
                EventRole::Object,
            ),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::PermissionUnusedThisTurn,
        ])),
        additional_costs: vec![],
        life_for_mana_value: false,
        exiled_instead_of_graveyard: false,
    }))
}
