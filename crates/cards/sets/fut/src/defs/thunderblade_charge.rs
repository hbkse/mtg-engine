use crate::helpers::*;
use crate::ids::THUNDERBLADE_CHARGE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;

// Thunderblade Charge: Thunderblade Charge deals 3 damage to any target.
// Whenever one or more creatures you control deal combat damage to a player, if this card is in your graveyard, you may pay {2}{R}{R}{R}. If you do, you may cast it without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THUNDERBLADE_CHARGE, "Thunderblade Charge", "{1}{R}{R}")
        .with_ability(
            // Rule 113.6j: it triggers only while this card is in the graveyard.
            Ability::triggered_from_graveyard(
                Trigger::OneOrMore(
                    EventFilter::player_dealt_damage(Who::Any, Some(true))
                        .source(creatures_you_control()),
                ),
                // Rule 603.4: checked again as it resolves.
                Some(Condition::this_card_in_your_graveyard()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}{R}{R}{R}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::CastIfAble {
less: 0,
                        what: Objects::This,
                        player: PlayerRef::Controller,
                        free: true,
                        optional: true,
                        exiled_instead_of_graveyard: false,
                        cost: None,
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        spell_max_mana_value: None,
                        spells: None,
                    })),
                    otherwise: None,
                },
            )
            .with_text("Whenever one or more creatures you control deal combat damage to a player, if this card is in your graveyard, you may pay {2}{R}{R}{R}. If you do, you may cast it without paying its mana cost."),
        )
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
}
