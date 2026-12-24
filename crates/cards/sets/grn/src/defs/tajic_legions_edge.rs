use crate::helpers::*;
use crate::ids::TAJIC_LEGIONS_EDGE;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{FirstStrike, Haste},
    StaticAbility,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Tajic, Legion's Edge: Haste
// Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
// Prevent all noncombat damage that would be dealt to other creatures you control.
// {R}{W}: Tajic gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAJIC_LEGIONS_EDGE,
        "Tajic, Legion's Edge",
        "{1}{R}{W}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(Ability::mentor())
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: Some(false),
        to: Some(creatures_you_control().other()),
        from: None,
        to_player: None,
        amount: Default::default(),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{R}{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, FirstStrike),
        )
        .with_text("{R}{W}: Tajic gains first strike until end of turn."),
    )
}
