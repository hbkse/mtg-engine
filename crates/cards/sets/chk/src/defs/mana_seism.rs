use crate::ids::MANA_SEISM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Mana Seism: Sacrifice any number of lands, then add that much {C}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MANA_SEISM, "Mana Seism", "{1}{R}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 107.1c: "any number" may be none.
            Effect::choose_any_number(
                PlayerRef::Controller,
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )
            .named("chosen"),
            Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
            Effect::ProduceMana {
                mana: ManaProduce::ChoiceCounted {
                    options: vec![ManaType::Colorless],
                    count: Amount::named("sacrificed"),
                },
                restriction: None,
                rider: None,
                persistent: false,
            },
        ]),
    )
}
