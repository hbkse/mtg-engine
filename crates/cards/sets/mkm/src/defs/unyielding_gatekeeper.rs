use crate::helpers::{nonland_permanent, token};
use crate::ids::UNYIELDING_GATEKEEPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Unyielding Gatekeeper: Disguise {1}{W} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// When this creature is turned face up, exile another target nonland permanent. If you controlled it, return it to the battlefield tapped. Otherwise, its controller creates a 2/2 white and blue Detective creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(UNYIELDING_GATEKEEPER, "Unyielding Gatekeeper", "{1}{W}", &["Elephant", "Cleric"], 3, 2)
        .with_ability(Ability::disguise("{1}{W}"))
        .with_ability(
            Ability::triggered(
                Trigger::turned_face_up(),
                vec![TargetSpec::object(nonland_permanent().other())],
                Effect::seq(vec![
                    Effect::if_else(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::in_zone(FilterZone::Any).you_control(),
                        },
                        Effect::seq(vec![
                            Effect::exile(Objects::Target(0)).named("exiled"),
                            // Under the control of the player who controlled it
                            // (the ability's controller), not its owner.
                            Effect::PutOntoBattlefield {
                                what: Objects::named("exiled"),
                                owner_controls: false,
                                tapped: true,
                                counters: vec![],
                                under: None,
                                attached_to: None,
                            },
                        ]),
                        Effect::seq(vec![
                            Effect::exile(Objects::Target(0)),
                            Effect::create_tokens_for(
                                PlayerRef::ControllerOfTarget(0),
                                token("mkm", token_ids::DETECTIVE),
                                Amount::Fixed(1),
                            ),
                        ]),
                    ),
                ]),
            )
            .with_text("When this creature is turned face up, exile another target nonland permanent. If you controlled it, return it to the battlefield tapped. Otherwise, its controller creates a 2/2 white and blue Detective creature token."),
        )
}
