use crate::helpers::*;
use crate::ids::PALAZZO_ARCHERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Palazzo Archers: Reach
// Whenever a creature with flying attacks you or a planeswalker you control, this creature deals damage equal to its power to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PALAZZO_ARCHERS, "Palazzo Archers", "{2}{G}", &["Human", "Archer"], 2, 3)
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::triggered(
                Trigger::attacks(
                    ObjectFilter::creature()
                        .with_keyword(Keyword::Flying)
                        .attacking_you_or_your_planeswalker(),
                ),
                vec![],
                deals_its(Objects::This, That::Triggering, Quantity::Power),
            )
            .with_text("Whenever a creature with flying attacks you or a planeswalker you control, this creature deals damage equal to its power to that creature."),
        )
}
