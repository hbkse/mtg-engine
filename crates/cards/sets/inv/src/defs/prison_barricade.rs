use crate::helpers::*;
use crate::ids::PRISON_BARRICADE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Prison Barricade: Defender (This creature can't attack.)
// Kicker {1}{W} (You may pay an additional {1}{W} as you cast this spell.)
// If this creature was kicked, it enters with a +1/+1 counter on it and with "This creature can attack as though it didn't have defender."
pub fn card() -> CardDefinition {
    let card = CardDefinition::creature(
        PRISON_BARRICADE,
        "Prison Barricade",
        "{1}{W}",
        &["Wall"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::kicker("{1}{W}"));
    enters_kicked_with(
        card,
        Condition::Kicked,
        Amount::Fixed(1),
        Ability::Static(StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        }),
    )
}
