use crate::ids::KUDZU;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Kudzu: Enchant land
// When enchanted land becomes tapped, destroy it. That land's controller may attach this Aura to a land of their choice.
pub fn card() -> CardDefinition {
    let land = || ObjectFilter::permanent().with_type(CardType::Land);
    // Its controller is read as it last existed once it's destroyed. The Aura
    // is still on the battlefield while this resolves (state-based actions
    // come after, rule 704.3), so it can be attached to the chosen land
    // (701.3a).
    let that_land_controller = PlayerRef::ControllerOf(That::Triggering);
    CardDefinition::aura(KUDZU, "Kudzu", "{1}{G}{G}", land())
        .with_ability(
            Ability::triggered(
                Trigger::becomes_tapped(ObjectFilter::attached()),
                vec![],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Triggering),
                    Effect::ChosenBy {
                        chooser: that_land_controller,
                        effect: Box::new(Effect::Optional {
                            effect: Box::new(Effect::seq(vec![
                                Effect::choose_objects(that_land_controller, land(), 1).named("chosen"),
                                Effect::Attach {
                                    what: Objects::This,
                                    to: Objects::named("chosen"),
                                },
                            ])),
                        }),
                    },
                ]),
            )
            .with_text("When enchanted land becomes tapped, destroy it. That land's controller may attach this Aura to a land of their choice."),
        )
}
