use crate::helpers::*;
use crate::ids::GOD_PHARAOHS_GIFT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::turn::Step;

// God-Pharaoh's Gift: At the beginning of combat on your turn, you may exile a creature card from your graveyard. If you do, create a token that's a copy of that card, except it's a 4/4 black Zombie. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GOD_PHARAOHS_GIFT, "God-Pharaoh's Gift", "{7}")
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        creature_card_in_your_graveyard(),
                        1,
                    ).named("chosen"),
                    Effect::exile(Objects::named("chosen")).named("exiled"),
                    // Rule 707.9b: not "in addition": the Zombie type replaces the types.
                    token_copy(
                        Objects::named("exiled"),
                        CopyExceptions {
                            power_toughness: Some((4, 4)),
                            set_colors: Some(vec![Color::Black]),
                            set_subtypes: Some(vec!["Zombie".into()]),
                            ..Default::default()
                        },
                    ).named("created"),
                    Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
                ])),
            },
        )
        .with_text("At the beginning of combat on your turn, you may exile a creature card from your graveyard. If you do, create a token that's a copy of that card, except it's a 4/4 black Zombie. It gains haste until end of turn."),
    )
}
