use crate::helpers::*;
use crate::ids::INVENTORY_MANAGEMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Inventory Management: Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// For each Aura and Equipment you control, you may attach it to a creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INVENTORY_MANAGEMENT, "Inventory Management", "{R}{W}")
        .with_keywords(&[Keyword::SplitSecond])
        .spell(
            vec![],
            Effect::ForEachObject {
                what: Objects::Matching(
                    ObjectFilter::permanent()
                        .subtype("Aura")
                        .subtype("Equipment")
                        .you_control(),
                ),
                effect: Box::new(Effect::seq(vec![
                    // "You may": up to one creature it can legally be attached to (701.3a).
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: creatures_you_control().attachable_by_all(Objects::Affected),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("host"),
                    Effect::Attach {
                        what: Objects::Affected,
                        to: Objects::named("host"),
                    },
                ])),
            },
        )
}
