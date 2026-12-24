use crate::helpers::*;
use crate::ids::CLAIM_OF_EREBOS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Claim of Erebos: Enchant creature
// Enchanted creature has "{1}{B}, {T}: Target player loses 2 life."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CLAIM_OF_EREBOS,
        "Claim of Erebos",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![mana("{1}{B}"), Cost::Tap],
                vec![TargetSpec::player()],
                lose(2, PlayerRef::Target(0)),
            )
            .with_text("{1}{B}, {T}: Target player loses 2 life."),
        ),
    }))
}
