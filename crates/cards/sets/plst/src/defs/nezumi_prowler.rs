use crate::ids::NEZUMI_PROWLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nezumi Prowler: Ninjutsu {1}{B} ({1}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// When this creature enters, target creature you control gains deathtouch and lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEZUMI_PROWLER,
        "Nezumi Prowler",
        "{1}{B}",
        &["Rat", "Ninja"],
        3,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::ninjutsu("{1}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
                Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
            ]),
        )
        .with_text("When this creature enters, target creature you control gains deathtouch and lifelink until end of turn."),
    )
}
