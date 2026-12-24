use crate::helpers::*;
use crate::ids::WINDCRAG_SIEGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Windcrag Siege: As this enchantment enters, choose Mardu or Jeskai.
// • Mardu — If a creature attacking causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
// • Jeskai — At the beginning of your upkeep, create a 1/1 red Goblin creature token. It gains lifelink and haste until end of turn.
// Rule 614.12c: "[Anchor word] — [ability]" means "as long as
// [anchor word] was chosen, this permanent has [ability]".
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WINDCRAG_SIEGE, "Windcrag Siege", "{1}{R}{W}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::AnchorWord))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(0),
            // Rule 603.2d.
            StaticAbility::triggers_additional_time_caused_by(
                ObjectFilter::permanent().you_control(),
                EventFilter::new(EventKind::Attacked),
            ),
        ))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(1),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(
                    Ability::triggered(
                        Trigger::your_upkeep(),
                        vec![],
                        Effect::seq(vec![
                            Effect::create_tokens(token("tdm", token_ids::GOBLIN_1_1_RED), 1).named("created"),
                            Effect::gain_keyword(Objects::named("created"), Keyword::Lifelink),
                            Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
                        ]),
                    )
                    .with_text("At the beginning of your upkeep, create a 1/1 red Goblin creature token. It gains lifelink and haste until end of turn."),
                ),
            },
        ))
}
