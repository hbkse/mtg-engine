use crate::helpers::*;
use crate::ids::STALKING_LEONIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Stalking Leonin: When this creature enters, secretly choose an opponent.
// Reveal the player you chose: Exile target creature that's attacking you if it's controlled by the chosen player. Activate only once.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STALKING_LEONIN,
        "Stalking Leonin",
        "{2}{W}",
        &["Cat", "Archer"],
        3,
        3,
    )
    // Rules 608.2d / 607.2d: linked to the next ability's "the chosen
    // player".
    .with_ability(
        Ability::when_enters(Effect::ChooseOpponent { secretly: true })
            .with_text("When this creature enters, secretly choose an opponent."),
    )
    // Any creature attacking you can be the target; who controls it matters
    // only as the ability resolves.
    .with_ability(
        Ability::Activated(ActivatedAbility {
            once_ever: true,
            ..ActivatedAbility::new(
                vec![Cost::RevealChosenPlayer],
                vec![TargetSpec::object(
                    ObjectFilter::creature().attacking_player(ControllerFilter::You),
                )],
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature()
                            .controlled_by(ControllerFilter::ChosenPlayer),
                    },
                    Effect::exile(Objects::Target(0)),
                ),
            )
        })
        .with_text("Reveal the player you chose: Exile target creature that's attacking you if it's controlled by the chosen player. Activate only once."),
    )
}
