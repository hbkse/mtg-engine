use crate::helpers::*;
use crate::ids::DISCIPLE_OF_THE_RING;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, SpellMode};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Disciple of the Ring: {1}, Exile an instant or sorcery card from your
// graveyard: Choose one —
// • Counter target noncreature spell unless its controller pays {2}.
// • This creature gets +1/+1 until end of turn.
// • Tap target creature.
// • Untap target creature.
pub fn card() -> CardDefinition {
    let mode = |targets, effect| SpellMode::new(targets, effect);
    CardDefinition::creature(
        DISCIPLE_OF_THE_RING,
        "Disciple of the Ring",
        "{3}{U}{U}",
        &["Human", "Wizard"],
        3,
        4,
    )
    .with_ability(
        // Rules 700.2 / 700.2a: the mode is chosen as it's activated.
        Ability::Activated(ActivatedAbility {
            modes: vec![
                mode(
                    vec![TargetSpec::noncreature_spell()],
                    // Rule 118.12: "unless its controller pays".
                    Effect::PayOrElse {
                        payer: PlayerRef::ControllerOfTarget(0),
                        cost: ResolutionCost::Mana {
                            mana: cost("{2}"),
                            life: 0,
                        },
                        then: None,
                        otherwise: Some(Box::new(Effect::counter(0))),
                    },
                ),
                mode(vec![], Effect::pump_self(1, 1)),
                mode(
                    vec![TargetSpec::creature()],
                    Effect::Tap(Objects::Target(0)),
                ),
                mode(
                    vec![TargetSpec::creature()],
                    Effect::Untap(Objects::Target(0)),
                ),
            ],
            ..ActivatedAbility::new(
                vec![
                    mana("{1}"),
                    Cost::ExileMatching(
                        ObjectFilter::card_in_graveyard()
                            .you_own()
                            .any_type(&[CardType::Instant, CardType::Sorcery]),
                    ),
                ],
                vec![],
                Effect::seq(vec![]),
            )
        })
        .with_text("{1}, Exile an instant or sorcery card from your graveyard: Choose one —"),
    )
}
