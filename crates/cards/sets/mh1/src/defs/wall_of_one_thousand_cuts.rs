use crate::helpers::*;
use crate::ids::WALL_OF_ONE_THOUSAND_CUTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wall of One Thousand Cuts: Defender, flying
// {W}: This creature can attack this turn as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_ONE_THOUSAND_CUTS,
        "Wall of One Thousand Cuts",
        "{3}{W}{W}",
        &["Wall"],
        3,
        5,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::gain_ability(
                Objects::This,
                Ability::Static(StaticAbility::AttackAsThoughNoDefender {
                    filter: ObjectFilter::attached_self(),
                }),
            ),
        )
        .with_text("{W}: This creature can attack this turn as though it didn't have defender."),
    )
}
