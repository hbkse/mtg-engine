use crate::helpers::*;
use crate::ids::RAVAGER_WURM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Ravager Wurm: Riot (This creature enters with your choice of a +1/+1 counter or haste.)
// When this creature enters, choose up to one —
// • This creature fights target creature you don't control.
// • Destroy target land with an activated ability that isn't a mana ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVAGER_WURM,
        "Ravager Wurm",
        "{3}{R}{G}{G}",
        &["Wurm"],
        4,
        5,
    )
    .with_ability(Ability::riot())
    .with_ability(
        Ability::triggered_modal_choose(
            Trigger::this_enters(),
            None,
            1,
            vec![
                (
                    vec![TargetSpec::object(opponents_creatures())],
                    Effect::Fight {
                        a: Objects::This,
                        b: Objects::Target(0),
                    },
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .with_activated_abilities(1, false),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
            ],
        )
        .choosing_up_to()
        .with_text("When this creature enters, choose up to one —\n• This creature fights target creature you don't control.\n• Destroy target land with an activated ability that isn't a mana ability."),
    )
}
