use crate::ids::BEAR_UMBRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bear Umbra: Enchant creature
// Enchanted creature gets +2/+2 and has "Whenever this creature attacks, untap all lands you control."
// Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and destroy this Aura.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BEAR_UMBRA,
        "Bear Umbra",
        "{2}{G}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        // "Its controller's lands": the attacking creature's controller.
        ability: Box::new(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::Untap(Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                )),
            )
            .with_text("Whenever this creature attacks, untap all lands you control."),
        ),
    }))
    .with_ability(Ability::umbra_armor())
}
