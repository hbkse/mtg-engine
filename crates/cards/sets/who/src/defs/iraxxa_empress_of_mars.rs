use crate::helpers::token;
use crate::ids::IRAXXA_EMPRESS_OF_MARS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Iraxxa, Empress of Mars: Trample
// Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.)
// Paradox — Whenever you cast a spell from anywhere other than your hand, create a 2/2 red Alien Warrior creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IRAXXA_EMPRESS_OF_MARS, "Iraxxa, Empress of Mars", "{2}{R}{R}", &["Alien", "Warrior"], 5, 4)
        .legendary()
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::battle_cry())
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().not_cast_from_hand()),
                vec![],
                Effect::create_tokens(token("who", token_ids::ALIEN_WARRIOR), 1),
            )
            .with_text("Paradox — Whenever you cast a spell from anywhere other than your hand, create a 2/2 red Alien Warrior creature token."),
        )
}
