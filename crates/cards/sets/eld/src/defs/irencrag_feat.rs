use crate::ids::IRENCRAG_FEAT;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::ObjectFilter;

// Irencrag Feat: Add seven {R}. You can cast only one more spell this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IRENCRAG_FEAT, "Irencrag Feat", "{1}{R}{R}{R}").spell(
        vec![],
        Effect::Sequence(vec![
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![Red; 7]),
                restriction: None,
                rider: None,
                persistent: false,
            },
            // Rules 608.2h / 101.2: the spells you've cast this turn (this
            // one included) plus two, fixed as it resolves: any spell after
            // the next one can't be cast.
            Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::CantCast {
                    spells: ObjectFilter::spell().nth_or_later_spell_this_turn_amount(
                        Amount::Plus(
                            Box::new(Amount::spells_cast_this_turn(ObjectFilter::spell())),
                            2,
                        ),
                    ),
                    casters: Who::You,
                },
            ),
        ]),
    )
}
