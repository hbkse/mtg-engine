use crate::ids::NETTLEVINE_BLIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nettlevine Blight: Enchant creature or land
// Enchanted permanent has "At the beginning of your end step, sacrifice this permanent and attach Nettlevine Blight to a creature or land you control."
pub fn card() -> CardDefinition {
    let creature_or_land =
        || ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Land]);
    CardDefinition::aura(
        NETTLEVINE_BLIGHT,
        "Nettlevine Blight",
        "{4}{B}{B}",
        creature_or_land(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                // Rule 201.5a: "Nettlevine Blight" is the granting Aura. The
                // enchanted permanent's controller chooses the new host.
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        creature_or_land().you_control(),
                        1,
                    ).named("chosen"),
                    Effect::Attach {
                        what: Objects::Matching(ObjectFilter::permanent().granting_source()),
                        to: Objects::named("chosen"),
                    },
                ]),
            )
            .with_text("At the beginning of your end step, sacrifice this permanent and attach Nettlevine Blight to a creature or land you control."),
        ),
    }))
}
