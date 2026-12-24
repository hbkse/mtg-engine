use crate::helpers::creatures_you_control;
use crate::ids::BALEFUL_BEHOLDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Baleful Beholder: When this creature enters, choose one —
// • Antimagic Cone — Each opponent sacrifices an enchantment of their choice.
// • Fear Ray — Creatures you control gain menace until end of turn. (A creature with menace can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BALEFUL_BEHOLDER, "Baleful Beholder", "{4}{B}{B}", &["Beholder"], 6, 5).with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![],
                    Effect::PlayerSacrifices {
                        player: PlayerRef::EachOpponent,
                        filter: ObjectFilter::permanent().with_type(CardType::Enchantment),
                        count: Amount::Fixed(1),
                    },
                ),
                (
                    vec![],
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control()),
                        Keyword::Menace,
                    ),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Antimagic Cone — Each opponent sacrifices an enchantment of their choice.\n• Fear Ray — Creatures you control gain menace until end of turn."),
    )
}
