use crate::helpers::*;
use crate::ids::EVENDO_BRUSHRAZER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Evendo Brushrazer: Whenever you sacrifice a nontoken permanent, exile the top card of your library.
// During your turn, as long as you've sacrificed a nontoken permanent this turn, you may play cards exiled with this creature.
// {T}, Sacrifice a land: Add {R}{R}.
pub fn card() -> CardDefinition {
    let nontoken = || ObjectFilter::permanent().token(false).you_control();
    CardDefinition::creature(
        EVENDO_BRUSHRAZER,
        "Evendo Brushrazer",
        "{2}{R}",
        &["Insect", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(nontoken()),
            vec![],
            Effect::ExileWithSource(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(1)),
            }),
        )
        .with_text(
            "Whenever you sacrifice a nontoken permanent, exile the top card of your library.",
        ),
    )
    // Rule 601.3: normal timing and costs.
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_exile().exiled_with_source(),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::happened_this_turn(
                EventFilter::new(EventKind::Sacrificed)
                    .by(Who::You)
                    .object(ObjectFilter::permanent().token(false)),
            ),
        ])),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(mana_ability(
        vec![
            Cost::Tap,
            Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
        ],
        Effect::produce(ManaProduce::Fixed(vec![ManaType::Red, ManaType::Red])),
    ))
}
