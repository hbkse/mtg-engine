use crate::ids::HULK_GAMMA_GOLIATH;
use mtg_engine_core::ability::{Ability, ActivatedKeyword, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Hulk, Gamma Goliath: Reach, trample
// Power-up abilities of other creatures you control cost {3} less to activate.
// Power-up — {6}{R}{G}: Put five +1/+1 counters on Hulk. (Activate each power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HULK_GAMMA_GOLIATH,
        "Hulk, Gamma Goliath",
        "{3}{R}{G}",
        &["Gamma", "Berserker", "Hero"],
        6,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach, Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::KeywordAbilitiesCostLess {
        keyword: ActivatedKeyword::PowerUp,
        filter: ObjectFilter::creature().you_control().other(),
        amount: 3,
        for_each: None,
    }))
    .with_ability(
        Ability::power_up(
            vec![Cost::Mana(
                ManaCost::parse("{6}{R}{G}").expect("a mana cost"),
            )],
            vec![],
            Effect::plus_one_counters_on_self(5),
        )
        .with_text("Power-up — {6}{R}{G}: Put five +1/+1 counters on Hulk."),
    )
}
