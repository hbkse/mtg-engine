use crate::helpers::*;
use crate::ids::TOMB_BLADE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Tomb Blade: Flying
// Whenever this creature deals combat damage to a player, that player loses life equal to the number of creatures they control unless they sacrifice a creature of their choice.
// Unearth {6}{B}{B}
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOMB_BLADE, "Tomb Blade", "{4}{B}{B}", &["Necron"], 5, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Triggering,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::creature(),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::LoseLife {
                        player: PlayerRef::Triggering,
                        amount: count(
                            ObjectFilter::creature()
                                .controlled_by(ControllerFilter::TriggeringPlayer),
                        ),
                    })),
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, that player loses life equal to the number of creatures they control unless they sacrifice a creature of their choice."),
        )
        .with_ability(Ability::unearth("{6}{B}{B}"))
}
