import XCTest

/// Utilise les applications déjà installées dans le simulateur, et prend des captures.
@MainActor
final class Essai: XCTestCase {
    private let systeme = XCUIApplication(bundleIdentifier: "com.apple.springboard")

    override func setUp() async throws { continueAfterFailure = false }

    private func lancer(_ nom: String) -> XCUIApplication {
        let app = XCUIApplication(bundleIdentifier: nom)
        app.launch()
        return app
    }

    private func capture(_ nom: String) {
        sleep(1)
        try? XCUIScreen.main.screenshot().pngRepresentation.write(to: URL(fileURLWithPath: "/tmp/captures-ios/\(nom).png"))
    }

    private func attendre(_ element: XCUIElement, _ secondes: Double = 15, _ ligne: UInt = #line) {
        if !element.waitForExistence(timeout: secondes) {
            capture("echec-\(ligne)")
            XCTFail("introuvable : \(element)", line: ligne)
        }
    }

    private func toucher(_ element: XCUIElement, _ ligne: UInt = #line) {
        attendre(element, 15, ligne)
        element.firstMatch.tap()
    }

    /// iOS propose parfois d'enregistrer le mot de passe.
    private func refuserMotDePasse() {
        let non = systeme.buttons["Not Now"]
        if non.waitForExistence(timeout: 3) { non.tap() }
    }

    /// Balaie le milieu de la page : 1 vers la suivante, -1 vers la précédente.
    private func balayer(_ app: XCUIApplication, _ vers: Int, _ hauteur: Double = 0.55) {
        let droite = app.coordinate(withNormalizedOffset: CGVector(dx: 0.88, dy: hauteur))
        let gauche = app.coordinate(withNormalizedOffset: CGVector(dx: 0.14, dy: hauteur))
        (vers > 0 ? droite : gauche).press(forDuration: 0.02, thenDragTo: vers > 0 ? gauche : droite, withVelocity: .fast, thenHoldForDuration: 0)
        sleep(1)
    }

    private func choisi(_ app: XCUIApplication, _ nom: String, _ ligne: UInt = #line) {
        if !app.buttons[nom].firstMatch.isSelected {
            capture("echec-\(ligne)")
            XCTFail("l'onglet \(nom) devrait être choisi", line: ligne)
        }
    }

    func test0Vitrine() {
        let app = lancer("dev.prust.showcase")
        attendre(app.buttons["Feed"])
        sleep(3)
        capture("v01-fil")
        balayer(app, 1)
        choisi(app, "Videos")
        sleep(3)
        capture("v02-videos")
        app.swipeUp()
        sleep(2)
        capture("v03-videos-suivante")
        balayer(app, 1)
        choisi(app, "Gallery")
        capture("v04-galerie")
        balayer(app, 1)
        choisi(app, "Calendar")
        capture("v05-agenda")
        balayer(app, 1)
        choisi(app, "Calendar")
        for _ in 0..<3 { balayer(app, -1) }
        choisi(app, "Feed")
        // Les cercles gardent leur propre geste.
        balayer(app, 1, 0.21)
        choisi(app, "Feed")
        balayer(app, -1, 0.21)
        app.swipeUp()
        sleep(2)
        capture("v06-fil-video")
        app.swipeUp()
        sleep(1)
        capture("v07-fil-suite")
        toucher(app.buttons["Home"])
        sleep(1)
        capture("v08-remonte")
        toucher(app.buttons["Create"])
        attendre(app.buttons["Reply"])
        capture("v09-panneau")
        toucher(app.buttons["Report"])
        attendre(app.staticTexts["Thanks, it is reported"])
        capture("v10-avis")
        // Le premier cercle, en haut à gauche.
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.12, dy: 0.228)).tap()
        attendre(app.buttons["Close"])
        capture("v11-story")
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.8, dy: 0.6)).tap()
        sleep(1)
        capture("v12-story-suivante")
        toucher(app.buttons["Close"])
        toucher(app.buttons["Map"])
        sleep(5)
        capture("v13-carte")
        toucher(app.buttons["Messages"])
        sleep(1)
        capture("v14-messages")
        toucher(app.staticTexts["Awa Decor"])
        attendre(app.staticTexts["Saturday team"])
        capture("v15-discussion")
        app.staticTexts["And the music?"].firstMatch.press(forDuration: 0.8)
        attendre(app.buttons["Reply"])
        capture("v16-menu-message")
        toucher(app.buttons["Reply"])
        attendre(app.staticTexts["Reply to Awa"])
        let champ = app.textFields["Message"]
        toucher(champ)
        champ.typeText("I will do it\n")
        attendre(app.staticTexts["I will do it"])
        capture("v17-reponse")
        // Retire la citation : son bouton « Annuler » ressemble à celui de la fenêtre des documents.
        toucher(app.buttons["Cancel"])
        toucher(app.buttons["Attach"])
        toucher(app.buttons["Pick a document"])
        // La première ouverture de Fichiers est lente dans le simulateur.
        let annuler = app.buttons.matching(NSPredicate(format: "label IN {'Cancel', 'Annuler'}")).firstMatch
        attendre(annuler, 90)
        capture("v18-document")
        annuler.tap()
        sleep(2)
        toucher(app.buttons["Back"])
        toucher(app.buttons["Profile"])
        sleep(2)
        capture("v19-profil")
        app.swipeUp()
        app.swipeUp()
        sleep(1)
        capture("v20-profil-bas")
        toucher(app.buttons["Delete the page"])
        attendre(app.alerts["Delete the page?"])
        app.alerts.buttons["Cancel"].tap()
    }

    func test1Compteur() {
        let app = lancer("dev.prust.counter")
        toucher(app.buttons["Add"])
        toucher(app.buttons["Add"])
        attendre(app.staticTexts["2"])
        capture("1-compteur")
    }

    func test2Taches() {
        let app = lancer("dev.prust.todo")
        let champ = app.textFields["New task"]
        toucher(champ)
        champ.typeText("Buy bread 😀\n")
        attendre(app.buttons["Buy bread 😀"])
        app.terminate()
        app.launch()
        attendre(app.buttons["Buy bread 😀"])
        capture("2-taches")
    }

    func test3Wenze() {
        let app = lancer("dev.prust.shop")
        attendre(app.buttons["Sign in"])
        capture("3-connexion")
        toucher(app.textFields["Name"])
        app.textFields["Name"].typeText("Awa Mbala")
        toucher(app.secureTextFields["Password"])
        app.secureTextFields["Password"].typeText("demo1234\n")
        refuserMotDePasse()
        attendre(app.staticTexts["Hello, Awa Mbala"])
        capture("4-accueil")
        toucher(app.buttons.containing(NSPredicate(format: "label BEGINSWITH 'Mango'")).firstMatch)
        toucher(app.buttons["More"])
        capture("5-produit")
        toucher(app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Add 3'")).firstMatch)
        toucher(app.buttons["Back"])
        toucher(app.buttons["Catalogue"])
        attendre(app.textFields["Search for a product"])
        capture("6-catalogue")
        toucher(app.buttons["Cart"])
        capture("7-panier")
        toucher(app.buttons["Place the order"])
        attendre(app.staticTexts["Thank you for your order"])
        capture("8-confirmation")
        toucher(app.buttons["Back"])
        toucher(app.buttons["Profile"])
        capture("9-profil")
    }

    func test4Palabre() {
        let app = lancer("framework.rust.discussion")
        toucher(app.textFields["Numéro de téléphone"])
        app.textFields["Numéro de téléphone"].typeText("0812345679")
        toucher(app.textFields["Nom"])
        app.textFields["Nom"].typeText("Awa iPhone")
        toucher(app.secureTextFields["Mot de passe"])
        app.secureTextFields["Mot de passe"].typeText("motdepasse\n")
        refuserMotDePasse()
        attendre(app.staticTexts["Awa iPhone, en ligne"])
        toucher(app.buttons["Ajouter un numéro"])
        toucher(app.textFields["Numéro de ton ami"])
        app.textFields["Numéro de ton ami"].typeText("0998765432\n")
        toucher(app.buttons["Écrire à Ben"])
        attendre(app.staticTexts["Dis bonjour à Ben !"])
        sleep(1)
        let champ = app.textFields["Message"]
        toucher(champ)
        // Le clavier de l'écran précédent finit peut-être de se fermer : on touche à nouveau.
        for _ in 0..<5 where !app.keyboards.firstMatch.waitForExistence(timeout: 2) { champ.tap() }
        sleep(1)
        champ.typeText("Salut Ben, on se voit samedi ?\n")
        attendre(app.staticTexts["Bien reçu : Salut Ben, on se voit samedi ?"])
        capture("10-discussion")
        toucher(app.buttons["Enregistrer un message vocal"])
        toucher(systeme.buttons["Allow"])
        sleep(3)
        toucher(app.buttons["Envoyer le message vocal"])
        toucher(app.buttons["Écouter"])
        attendre(app.staticTexts["Bien reçu : un fichier"])
        toucher(app.buttons["Joindre un fichier"])
        toucher(app.buttons["Position"])
        toucher(systeme.buttons["Allow While Using App"])
        attendre(app.buttons["Ouvrir la carte"], 30)
        sleep(5)
        capture("11-carte")
    }

    func test5Telephone() {
        let app = lancer("dev.prust.phone")
        toucher(app.buttons["Now"])
        toucher(systeme.buttons["Allow"])
        attendre(systeme.staticTexts["It was just sent."])
        capture("12-notification")
        sleep(6)
        toucher(app.buttons["Where am I?"])
        toucher(systeme.buttons["Allow While Using App"])
        attendre(app.staticTexts["-4.3250"], 30)
        capture("13-position")
        app.swipeDown()
        toucher(app.buttons["Choose"])
        let photo = app.images.matching(NSPredicate(format: "label BEGINSWITH 'Photo,' OR identifier == 'PXGGridLayout-Info'")).firstMatch
        attendre(photo, 30)
        sleep(2)
        photo.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
        attendre(app.buttons["Delete"], 20)
        capture("14-photo")
        toucher(app.buttons["Delete"])
        attendre(app.alerts["Delete the photo?"])
        capture("15-question")
        toucher(app.alerts.buttons["Delete"])
        XCTAssertTrue(app.buttons["Delete"].waitForNonExistence(timeout: 5))
    }

    func test7Formulaire() {
        let app = lancer("dev.prust.booking")
        toucher(app.buttons["From"])
        toucher(app.buttons["Kinshasa"])
        toucher(app.buttons["To"])
        capture("17-liste")
        toucher(app.buttons["Matadi"])
        toucher(app.buttons["Departure day"])
        attendre(app.buttons["Done"])
        capture("18-date")
        toucher(app.buttons["Done"])
        toucher(app.buttons["Departure time"])
        attendre(app.buttons["Done"])
        capture("19-heure")
        toucher(app.buttons["Done"])
        attendre(app.sliders["Luggage"])
        app.sliders["Luggage"].adjust(toNormalizedSliderPosition: 0.5)
        toucher(app.switches["Round trip"].switches.firstMatch)
        attendre(app.buttons["Return day"])
        app.swipeUp()
        toucher(app.buttons["I accept the travel conditions"])
        capture("20-formulaire")
        toucher(app.switches["Round trip"].switches.firstMatch)
        toucher(app.buttons["Prepare my request"])
        attendre(app.staticTexts["Request ready"])
        capture("21-demande")
    }

    func test6ApplicationNeuve() {
        let app = lancer("com.example.premiere-app")
        attendre(app.staticTexts["Hello!"])
        capture("16-nouvelle-app")
    }
}
