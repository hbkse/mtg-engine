use crate::helpers::*;
use crate::ids::SOLTARI_GUERRILLAS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Soltari Guerrillas: Shadow (This creature can block or be blocked by only creatures with shadow.)
// {0}: The next time this creature would deal combat damage to an opponent this turn, it deals that damage to target creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLTARI_GUERRILLAS,
        "Soltari Guerrillas",
        "{2}{R}{W}",
        &["Soltari", "Soldier"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        Ability::activated(
            vec![mana("{0}")],
            vec![TargetSpec::creature()],
            DamageShield::to(DamageTo::Players(PlayerRef::EachOpponent))
                .next_time()
                .combat()
                .from(Objects::This)
                .redirect_to(DamageTo::Target(0))
                .effect(),
        )
        .with_text("{0}: The next time this creature would deal combat damage to an opponent this turn, it deals that damage to target creature instead."),
    )
}
