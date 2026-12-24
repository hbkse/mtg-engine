use crate::helpers::*;
use crate::ids::BOROMIR_WARDEN_OF_THE_TOWER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Boromir, Warden of the Tower: Vigilance
// Whenever an opponent casts a spell, if no mana was spent to cast it, counter that spell.
// Sacrifice Boromir: Creatures you control gain indestructible until end of turn. The Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOROMIR_WARDEN_OF_THE_TOWER, "Boromir, Warden of the Tower", "{2}{W}", &["Human", "Soldier"], 3, 3)
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered_if(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            Condition::AmountEquals {
                amount: mana_spent_on(Objects::Triggering),
                n: 0,
            },
            vec![],
            Effect::counter(Objects::Triggering),
        )
        .with_text("Whenever an opponent casts a spell, if no mana was spent to cast it, counter that spell."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::Indestructible,
                ),
                Effect::ring_tempts_you(),
            ]),
        )
        .with_text("Sacrifice Boromir: Creatures you control gain indestructible until end of turn. The Ring tempts you."),
    )
}
