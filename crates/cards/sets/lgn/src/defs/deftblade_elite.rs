use crate::helpers::*;
use crate::ids::DEFTBLADE_ELITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deftblade Elite: Provoke (Whenever this creature attacks, you may have target creature defending player controls untap and block it if able.)
// {1}{W}: Prevent all combat damage that would be dealt to and dealt by this creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEFTBLADE_ELITE,
        "Deftblade Elite",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(Ability::provoke())
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![],
            Effect::seq(vec![
                DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                    .combat()
                    .effect(),
                DamageShield::dealt_by(Objects::This).combat().effect(),
            ]),
        )
        .with_text("{1}{W}: Prevent all combat damage that would be dealt to and dealt by this creature this turn."),
    )
}
