use crate::ids::MEMORY_VAMPIRE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Memory Vampire: Flying
// Whenever this creature deals combat damage to a player, any number of target players each mill that many cards. Then you may collect evidence 9. When you do, you may cast target nonland card from defending player's graveyard without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MEMORY_VAMPIRE, "Memory Vampire", "{4}{U}{B}", &["Vampire", "Detective"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![TargetSpec::player().any_number()],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::EachTargetPlayer,
                        count: Amount::EventAmount,
                    },
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::collect_evidence(9),
                        // Rule 603.12: a reflexive trigger, its target chosen
                        // once evidence is collected.
                        then: Some(Box::new(Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::object(
                                ObjectFilter::card_in_graveyard()
                                    .not_type(CardType::Land)
                                    .owned_by(ControllerFilter::DefendingPlayer),
                            )],
                            effect: Box::new(Effect::may_cast(Objects::Target(0), true)),
                        })),
                        otherwise: None,
                    },
                ]),
            )
            .with_text("Whenever this creature deals combat damage to a player, any number of target players each mill that many cards. Then you may collect evidence 9. When you do, you may cast target nonland card from defending player's graveyard without paying its mana cost."),
        )
}
