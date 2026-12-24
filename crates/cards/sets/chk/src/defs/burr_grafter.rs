use crate::ids::BURR_GRAFTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Burr Grafter: Sacrifice this creature: Target creature gets +2/+2 until end of turn.
// Soulshift 3 (When this creature dies, you may return target Spirit card with mana value 3 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BURR_GRAFTER, "Burr Grafter", "{3}{G}", &["Spirit"], 2, 2)
        .with_ability(Ability::soulshift(3))
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::pump(0, 2, 2),
            )
            .with_text("Sacrifice this creature: Target creature gets +2/+2 until end of turn."),
        )
}
