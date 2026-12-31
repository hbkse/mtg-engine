use crate::helpers::*;
use crate::ids::TUKTUK_SCRAPPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::Window;
use mtg_engine_core::target::*;

// Tuktuk Scrapper: Whenever this creature or another Ally you control enters, you may destroy target artifact. If that artifact is put into a graveyard this way, this creature deals damage to that artifact's controller equal to the number of Allies you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TUKTUK_SCRAPPER, "Tuktuk Scrapper", "{3}{R}", &["Goblin", "Artificer", "Ally"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Destroy(Objects::Target(0)),
                    Effect::when(
                        Condition::Happened {
                            event: EventFilter::new(EventKind::ZoneChange)
                                .from(FilterZone::Battlefield)
                                .to(FilterZone::Graveyard),
                            window: Window::ThisResolution,
                        },
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                            amount: count(ObjectFilter::permanent().you_control().subtype("Ally")),
                        },
                    ),
                ])),
            },
        )
        .with_text("Whenever this creature or another Ally you control enters, you may destroy target artifact. If that artifact is put into a graveyard this way, this creature deals damage to that artifact's controller equal to the number of Allies you control."),
    )
}
