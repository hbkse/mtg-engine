use crate::helpers::*;
use crate::ids::GLACIERWOOD_SIEGE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Land;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Glacierwood Siege: As this enchantment enters, choose Temur or Sultai.
// • Temur — Whenever you cast an instant or sorcery spell, target player mills four cards.
// • Sultai — You may play lands from your graveyard.
// Rule 614.12c: "[Anchor word] — [ability]" means "as long as
// [anchor word] was chosen, this permanent has [ability]".
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GLACIERWOOD_SIEGE, "Glacierwood Siege", "{1}{G}{U}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::AnchorWord))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(0),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(
                    Ability::triggered(
                        Trigger::casts(Who::You, instant_or_sorcery_spell()),
                        vec![TargetSpec::player()],
                        Effect::Mill {
                            player: PlayerRef::Target(0),
                            count: Amount::Fixed(4),
                        },
                    )
                    .with_text("Whenever you cast an instant or sorcery spell, target player mills four cards."),
                ),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(1),
            StaticAbility::MayPlay {
                exiled_instead_of_graveyard: false,
                filter: ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(Land),
                cast_only: false,
                free: false,
                once_per_type: false,
                condition: None,
                additional_costs: vec![],
                life_for_mana_value: false,
            },
        ))
}
