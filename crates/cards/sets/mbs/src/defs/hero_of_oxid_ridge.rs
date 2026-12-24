use crate::ids::HERO_OF_OXID_RIDGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hero of Oxid Ridge: Haste
// Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.)
// Whenever this creature attacks, creatures with power 1 or less can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERO_OF_OXID_RIDGE,
        "Hero of Oxid Ridge",
        "{2}{R}{R}",
        &["Human", "Knight"],
        4,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::battle_cry())
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            // The filter is judged continuously (a rules change, 611.2c
            // doesn't lock it in).
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature().max_power(1),
                restriction: Restriction::CantBlock,
            })]),
        )
        .with_text(
            "Whenever this creature attacks, creatures with power 1 or less can't block this turn.",
        ),
    )
}
