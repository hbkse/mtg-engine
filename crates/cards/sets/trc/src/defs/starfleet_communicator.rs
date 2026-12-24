use crate::helpers::*;
use crate::ids::STARFLEET_COMMUNICATOR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Starfleet Communicator: When you cast this spell, copy it. (The copy becomes a token.)
// Equipped creature has "Whenever this creature attacks, draw X cards, then you may put up to X land cards from your hand onto the battlefield tapped, where X is the number of other creatures you control with a Communicator attached to them."
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(STARFLEET_COMMUNICATOR, "Starfleet Communicator", "{3}", "{1}")
        .with_subtypes(&["Communicator", "Equipment"])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::copy_spell_same_targets(Objects::Triggering),
            )
            .with_text("When you cast this spell, copy it."),
        )
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::this_attacks(),
                    vec![],
                    Effect::seq(vec![
                        // Rule 608.2h: X is calculated once, as it resolves.
                        Effect::call_amount(
                            "x",
                            count(
                                creatures_you_control().other().has_attached(
                                    ObjectFilter::permanent().subtype("Communicator"),
                                ),
                            ),
                        ),
                        Effect::DrawCards {
                            player: PlayerRef::Controller,
                            count: Amount::named("x"),
                        },
                        Effect::ChooseObjects {
                            chooser: PlayerRef::Controller,
                            filter: ObjectFilter::card_in_hand()
                                .with_type(CardType::Land)
                                .you_own(),
                            count: Amount::named("x"),
                            add_to_chosen: false,
                            per_type: false,
                            up_to: true,
                            together: vec![],
                        }
                        .named("lands"),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("lands"),
                            owner_controls: false,
                            tapped: true,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        },
                    ]),
                )
                .with_text("Whenever this creature attacks, draw X cards, then you may put up to X land cards from your hand onto the battlefield tapped, where X is the number of other creatures you control with a Communicator attached to them."),
            ),
        }))
}
