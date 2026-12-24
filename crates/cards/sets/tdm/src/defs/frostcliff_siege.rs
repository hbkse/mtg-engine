use crate::helpers::*;
use crate::ids::FROSTCLIFF_SIEGE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Frostcliff Siege: As this enchantment enters, choose Jeskai or Temur.
// • Jeskai — Whenever one or more creatures you control deal combat damage to a player, draw a card.
// • Temur — Creatures you control get +1/+0 and have trample and haste.
// Rule 614.12c: "[Anchor word] — [ability]" means "as long as
// [anchor word] was chosen, this permanent has [ability]".
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FROSTCLIFF_SIEGE, "Frostcliff Siege", "{1}{U}{R}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::AnchorWord))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(0),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(
                    Ability::triggered(
                        Trigger::OneOrMore(
                            EventFilter::new(EventKind::DamageDealt)
                                .source(creatures_you_control())
                                .by(Who::Any)
                                .with(EventPredicate::Combat(true)),
                        ),
                        vec![],
                        Effect::draw(1),
                    )
                    .with_text("Whenever one or more creatures you control deal combat damage to a player, draw a card."),
                ),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(1),
            StaticAbility::ModifyPowerToughness {
                filter: creatures_you_control(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(1),
            StaticAbility::GrantAbility {
                filter: creatures_you_control(),
                ability: Box::new(Ability::Keyword(Keyword::Trample)),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(1),
            StaticAbility::GrantAbility {
                filter: creatures_you_control(),
                ability: Box::new(Ability::Keyword(Keyword::Haste)),
            },
        ))
}
